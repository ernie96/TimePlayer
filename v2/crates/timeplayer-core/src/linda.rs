//! Speech through Linda, the Linux port of NVDA (https://github.com/Mudb0y/linda). Linda reads GTK programs
//! through AT-SPI but reads live regions only on web pages, so TimePlayer's announcements would go unheard.
//! Linda does take NVDA's controller-client calls (speak text, cancel speech) on a local bridge it made for
//! Windows programs under Wine; TimePlayer uses that bridge for everything it says while Linda runs.
//!
//! The bridge: Linda writes `$XDG_RUNTIME_DIR/linda/wine-bridge.json` (a 0600 file in a 0700 folder) with a
//! port on 127.0.0.1 and a token; frames are a little-endian u32 length and JSON. A "hello" frame with the
//! token comes first, then "request" frames ("controller.speakText" with "text", "controller.cancelSpeech"),
//! each answered with a "response" frame.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const PROTOCOL_VERSION: i64 = 1;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const ANSWER_TIMEOUT: Duration = Duration::from_secs(2);
/// How long the answer to "is Linda running?" is kept; it's asked for every line spoken.
const CHECK_LIFETIME: Duration = Duration::from_secs(3);
const MAX_FRAME: u32 = 1024 * 1024;
/// Linda refuses frames over 16 MiB; a line of speech never needs more than this.
const MAX_TEXT_CHARS: usize = 20_000;
/// The bridge's "method not found", for a request from Linda TimePlayer has no answer to.
const NOT_FOUND: i64 = 404;

/// Where Linda says how to reach it, as Linda itself works it out.
pub fn discovery_file() -> PathBuf {
    if let Some(explicit) = std::env::var_os("LINDA_WINE_BRIDGE_INFO").filter(|p| !p.is_empty()) {
        return PathBuf::from(explicit);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| {
        let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
        cache.unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".cache")).join("linda-runtime")
    });
    runtime.join("linda").join("wine-bridge.json")
}

/// The port and token from Linda's discovery file, when Linda (the process named there) is running.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bridge {
    port: u16,
    token: String,
}

fn read_bridge(path: &Path) -> Option<Bridge> {
    let info: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    if info.get("protocolVersion").and_then(Value::as_i64).is_some_and(|v| v != PROTOCOL_VERSION) {
        return None;
    }
    let port = u16::try_from(info.get("port")?.as_u64()?).ok().filter(|p| *p != 0)?;
    let token = info.get("token")?.as_str()?.to_owned();
    // A file left behind by a Linda that crashed names a process that is gone.
    if let Some(pid) = info.get("pid").and_then(Value::as_u64)
        && cfg!(target_os = "linux")
        && !Path::new(&format!("/proc/{pid}")).exists()
    {
        return None;
    }
    Some(Bridge { port, token })
}

fn write_frame(stream: &mut TcpStream, message: &Value) -> std::io::Result<()> {
    let payload = serde_json::to_vec(message).map_err(std::io::Error::other)?;
    let mut frame = (payload.len() as u32).to_le_bytes().to_vec();
    frame.extend_from_slice(&payload);
    stream.write_all(&frame)
}

fn read_frame(stream: &mut TcpStream) -> std::io::Result<Value> {
    let mut header = [0u8; 4];
    stream.read_exact(&mut header)?;
    let size = u32::from_le_bytes(header);
    if size == 0 || size > MAX_FRAME {
        return Err(std::io::Error::other(format!("Linda sent a frame of {size} bytes")));
    }
    let mut payload = vec![0u8; size as usize];
    stream.read_exact(&mut payload)?;
    serde_json::from_slice(&payload).map_err(std::io::Error::other)
}

/// One connection to Linda's bridge.
struct Session {
    stream: TcpStream,
    next_id: i64,
}

impl Session {
    fn open(bridge: &Bridge) -> std::io::Result<Self> {
        let address = SocketAddr::from(([127, 0, 0, 1], bridge.port));
        let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
        stream.set_read_timeout(Some(ANSWER_TIMEOUT))?;
        stream.set_write_timeout(Some(ANSWER_TIMEOUT))?;
        stream.set_nodelay(true)?;
        // Linda checks these as it does for a Wine program: TimePlayer gives its own process and name.
        write_frame(
            &mut stream,
            &json!({
                "type": "hello", "id": 1, "protocolVersion": PROTOCOL_VERSION, "token": bridge.token,
                "arch": "x64", "winePid": std::process::id(), "exeName": "TimePlayer", "prefixId": "native", "desktopNamespace": ""
            }),
        )?;
        let mut session = Session { stream, next_id: 2 };
        session.answer_to(1)?;
        Ok(session)
    }

    /// Waits for the response to request `id`, answering any request Linda makes meanwhile.
    fn answer_to(&mut self, id: i64) -> std::io::Result<()> {
        loop {
            let frame = read_frame(&mut self.stream)?;
            match frame.get("type").and_then(Value::as_str) {
                Some("response") if frame.get("id").and_then(Value::as_i64) == Some(id) => {
                    return if frame.get("ok").and_then(Value::as_bool) == Some(false) {
                        Err(std::io::Error::other(format!("Linda refused: {}", frame.get("error").cloned().unwrap_or(Value::Null))))
                    } else {
                        Ok(())
                    };
                }
                Some("request") => {
                    if let Some(asked) = frame.get("id").and_then(Value::as_i64) {
                        write_frame(
                            &mut self.stream,
                            &json!({ "type": "response", "id": asked, "ok": false, "error": { "code": NOT_FOUND, "message": "TimePlayer has no such method" } }),
                        )?;
                    }
                }
                _ => {}
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> std::io::Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        write_frame(&mut self.stream, &json!({ "type": "request", "id": id, "method": method, "params": params }))?;
        self.answer_to(id)
    }

    fn speak(&mut self, text: &str, interrupt: bool) -> std::io::Result<()> {
        if interrupt {
            self.call("controller.cancelSpeech", json!({}))?;
        }
        self.call("controller.speakText", json!({ "text": text }))
    }
}

struct Line {
    text: String,
    interrupt: bool,
}

struct Speaker {
    lines: Mutex<Sender<Line>>,
    checked: Mutex<Option<(Instant, bool)>>,
    discovery: PathBuf,
}

/// Sends lines to Linda on a thread of its own, so a Linda that has stopped answering never holds up
/// TimePlayer's window. A broken connection is opened again for the next line.
fn run(discovery: PathBuf, lines: Receiver<Line>) {
    let mut session: Option<Session> = None;
    for line in lines {
        for attempt in 0..2 {
            if session.is_none() {
                session = read_bridge(&discovery).and_then(|bridge| match Session::open(&bridge) {
                    Ok(s) => {
                        log::info!("Speaking through Linda.");
                        Some(s)
                    }
                    Err(e) => {
                        log::warn!("Linda's bridge didn't answer: {e}");
                        None
                    }
                });
            }
            let Some(open) = session.as_mut() else { break };
            match open.speak(&line.text, line.interrupt) {
                Ok(()) => break,
                Err(e) => {
                    session = None;
                    if attempt == 1 {
                        log::warn!("Linda didn't take a line: {e}");
                    }
                }
            }
        }
    }
}

fn speaker() -> &'static Speaker {
    static SPEAKER: OnceLock<Speaker> = OnceLock::new();
    SPEAKER.get_or_init(|| {
        let (sender, receiver) = channel();
        let discovery = discovery_file();
        let worker_discovery = discovery.clone();
        let _ = std::thread::Builder::new().name("linda speech".into()).spawn(move || run(worker_discovery, receiver));
        Speaker { lines: Mutex::new(sender), checked: Mutex::new(None), discovery }
    })
}

/// Whether Linda is running for this user (checked at most every few seconds).
pub fn is_running() -> bool {
    let speaker = speaker();
    let mut checked = speaker.checked.lock().unwrap();
    if let Some((at, running)) = *checked
        && at.elapsed() < CHECK_LIFETIME
    {
        return running;
    }
    let running = read_bridge(&speaker.discovery).is_some();
    *checked = Some((Instant::now(), running));
    running
}

/// Says `text` through Linda; `interrupt` stops what Linda is saying first. False when Linda isn't running,
/// so the caller can use another way.
pub fn speak(text: &str, interrupt: bool) -> bool {
    if text.trim().is_empty() || !is_running() {
        return false;
    }
    let text: String = text.chars().take(MAX_TEXT_CHARS).collect();
    speaker().lines.lock().unwrap().send(Line { text, interrupt }).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// A stand-in for Linda's bridge that records what it is asked and answers every request.
    fn fake_linda(token: &'static str, asked: Arc<Mutex<Vec<Value>>>) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let asked = asked.clone();
                std::thread::spawn(move || {
                    let mut stream = stream;
                    let Ok(hello) = read_frame(&mut stream) else { return };
                    if hello["token"] != token || hello["type"] != "hello" || hello["protocolVersion"] != 1 {
                        let _ = write_frame(&mut stream, &json!({ "type": "response", "id": hello["id"], "ok": false, "error": { "code": 401 } }));
                        return;
                    }
                    let _ = write_frame(&mut stream, &json!({ "type": "response", "id": hello["id"], "ok": true, "result": { "sessionId": 1 } }));
                    // Linda may ask something of its own; TimePlayer must answer and carry on.
                    let _ = write_frame(&mut stream, &json!({ "type": "request", "id": 99, "method": "client.windowInfo", "params": {} }));
                    while let Ok(frame) = read_frame(&mut stream) {
                        let is_request = frame["type"] == "request";
                        let answer = json!({ "type": "response", "id": frame["id"], "ok": true, "result": { "status": 0 } });
                        asked.lock().unwrap().push(frame);
                        if is_request && write_frame(&mut stream, &answer).is_err() {
                            return;
                        }
                    }
                });
            }
        });
        port
    }

    fn discovery(port: u16, token: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("tp-linda-{}.json", uuid::Uuid::new_v4().simple()));
        std::fs::write(&path, json!({ "port": port, "token": token, "pid": std::process::id(), "protocolVersion": 1 }).to_string()).unwrap();
        path
    }

    #[test]
    fn speaks_and_interrupts_through_the_bridge() {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let port = fake_linda("secret", asked.clone());
        let path = discovery(port, "secret");
        let bridge = read_bridge(&path).unwrap();
        let mut session = Session::open(&bridge).unwrap();
        session.speak("Playing Song", true).unwrap();
        session.speak("Captions", false).unwrap();
        let asked = asked.lock().unwrap();
        // Linda's own request got an answer (while TimePlayer waited for its first reply).
        assert!(asked.iter().any(|f| f["type"] == "response" && f["id"] == 99 && f["ok"] == false));
        let requests: Vec<&Value> = asked.iter().filter(|f| f["type"] == "request").collect();
        let methods: Vec<&str> = requests.iter().filter_map(|f| f["method"].as_str()).collect();
        assert_eq!(methods, ["controller.cancelSpeech", "controller.speakText", "controller.speakText"]);
        assert_eq!(requests[1]["params"]["text"], "Playing Song");
        assert_eq!(requests[2]["params"]["text"], "Captions");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_wrong_token_or_no_linda_is_refused() {
        let port = fake_linda("secret", Arc::default());
        let path = discovery(port, "other");
        assert!(Session::open(&read_bridge(&path).unwrap()).is_err());
        let _ = std::fs::remove_file(path);
        assert_eq!(read_bridge(Path::new("/nonexistent/wine-bridge.json")), None);
        let stale = std::env::temp_dir().join(format!("tp-linda-{}.json", uuid::Uuid::new_v4().simple()));
        std::fs::write(&stale, r#"{"port":0,"token":"t"}"#).unwrap();
        assert_eq!(read_bridge(&stale), None, "no port");
        let _ = std::fs::remove_file(stale);
    }
}
