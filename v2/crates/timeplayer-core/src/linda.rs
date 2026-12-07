//! Whether Linda, the Linux port of NVDA (https://github.com/Mudb0y/linda), is running. Linda speaks the
//! AT-SPI "object:announcement" events of every program, in front or not (at-spi2-core sends that event for
//! ATK's announcement and notification signals, which TimePlayer's live region uses), but it isn't one of
//! the screen readers prism talks to. So while Linda runs, TimePlayer says everything through announcements,
//! also when it isn't the window in front and for captions, instead of through prism.
//!
//! Linda writes `$XDG_RUNTIME_DIR/linda/wine-bridge.json` while it runs (for its Wine bridge), naming its
//! process; that file, and the process being alive, is how TimePlayer tells.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long the answer is kept; it's asked for every line spoken.
const CHECK_LIFETIME: Duration = Duration::from_secs(3);

/// The file Linda writes while it runs, found the way Linda itself finds it.
pub fn running_file() -> PathBuf {
    if let Some(explicit) = std::env::var_os("LINDA_WINE_BRIDGE_INFO").filter(|p| !p.is_empty()) {
        return PathBuf::from(explicit);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| {
        let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
        cache.unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".cache")).join("linda-runtime")
    });
    runtime.join("linda").join("wine-bridge.json")
}

/// Whether the file says Linda is running: it names a process, and (on Linux) that process exists. A file
/// left behind by a Linda that crashed names a process that is gone.
fn says_running(path: &Path) -> bool {
    let Some(info) = std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else { return false };
    let Some(pid) = info.get("pid").and_then(Value::as_u64).filter(|p| *p > 0) else { return false };
    !cfg!(target_os = "linux") || Path::new(&format!("/proc/{pid}")).exists()
}

/// Whether Linda is running for this user (checked at most every few seconds).
pub fn is_running() -> bool {
    static CHECKED: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut checked = CHECKED.lock().unwrap();
    if let Some((at, running)) = *checked
        && at.elapsed() < CHECK_LIFETIME
    {
        return running;
    }
    let running = says_running(&running_file());
    *checked = Some((Instant::now(), running));
    running
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(contents: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("tp-linda-{}.json", uuid::Uuid::new_v4().simple()));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn running_only_while_the_named_process_exists() {
        let alive = file(&format!(r#"{{"port":40000,"token":"t","pid":{},"protocolVersion":1}}"#, std::process::id()));
        assert!(says_running(&alive));
        let no_pid = file(r#"{"port":40000,"token":"t"}"#);
        assert!(!says_running(&no_pid));
        assert!(!says_running(Path::new("/nonexistent/wine-bridge.json")));
        if cfg!(target_os = "linux") {
            let gone = file(r#"{"pid":4000000000}"#);
            assert!(!says_running(&gone));
            let _ = std::fs::remove_file(gone);
        }
        let _ = std::fs::remove_file(alive);
        let _ = std::fs::remove_file(no_pid);
    }
}
