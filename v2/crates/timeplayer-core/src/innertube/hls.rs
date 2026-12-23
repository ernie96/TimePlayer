//! YouTube's HLS playlist for a video, read as stream candidates. Since December 2026 googlevideo serves only
//! about the first minute of the plain addresses YouTube's apps are given and refuses the rest (HTTP 403);
//! the HLS playlist in the same answer still serves the whole video, in pieces of a few seconds. Each sound
//! track and each picture size is a playlist of its own, which mpv plays as it does any other address.

use std::collections::HashMap;

use crate::models::{StreamCandidate, is_descriptive_track_name};

/// AAC at about 128 kbit/s, which YouTube's HLS calls group 234; its other group is HE-AAC at about 48.
const AAC_LC_BITRATE: i64 = 128_000;
const HE_AAC_BITRATE: i64 = 48_000;

/// `KEY=value,KEY="quoted, with commas"` after the tag's colon.
fn attributes(line: &str) -> HashMap<String, String> {
    let mut found = HashMap::new();
    let mut rest = line.split_once(':').map(|(_, r)| r).unwrap_or("");
    while let Some((key, after)) = rest.split_once('=') {
        let (value, next) = match after.strip_prefix('"') {
            Some(quoted) => match quoted.split_once('"') {
                Some((value, next)) => (value, next.trim_start_matches(',')),
                None => (quoted, ""),
            },
            None => after.split_once(',').unwrap_or((after, "")),
        };
        found.insert(key.trim().to_owned(), value.to_owned());
        rest = next;
    }
    found
}

/// When the playlist's addresses stop working: the number after `/expire/` in its address.
pub(super) fn expiry(manifest_url: &str) -> Option<i64> {
    manifest_url.split("/expire/").nth(1)?.split('/').next()?.parse().ok()
}

/// The sound and picture playlists in a master playlist. `known` is what the same answer said about the
/// video's plain streams: a sound track there with the same ID gives its name and whether it's the default.
pub(super) fn candidates(master: &str, known: &[StreamCandidate]) -> Vec<StreamCandidate> {
    let lines: Vec<&str> = master.lines().map(str::trim).collect();
    let mut audio_codecs: HashMap<String, String> = HashMap::new();
    let mut video = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.starts_with("#EXT-X-STREAM-INF:") {
            continue;
        }
        let a = attributes(line);
        // Without a sound group the playlist carries its own sound, and TimePlayer plays sound separately.
        let (Some(group), Some(url)) = (a.get("AUDIO"), lines[i + 1..].iter().find(|l| !l.is_empty() && !l.starts_with('#'))) else { continue };
        let mut codecs = a.get("CODECS").map(|c| c.split(',').map(str::trim).collect::<Vec<_>>()).unwrap_or_default().into_iter();
        let video_codec = codecs.next().map(str::to_owned);
        if let Some(audio_codec) = codecs.next() {
            audio_codecs.entry(group.clone()).or_insert_with(|| audio_codec.to_owned());
        }
        let (width, height) = a.get("RESOLUTION").and_then(|r| r.split_once('x')).map(|(w, h)| (w.parse().ok(), h.parse().ok())).unwrap_or((None, None));
        video.push(StreamCandidate {
            url: (*url).to_owned(),
            format: "m3u8".into(),
            quality_label: height.map(|h: u32| format!("{h}p")),
            height,
            width,
            fps: a.get("FRAME-RATE").and_then(|f| f.parse::<f64>().ok()).map(|f| f.round() as u32),
            bitrate: a.get("BANDWIDTH").and_then(|b| b.parse().ok()),
            video_codec,
            video_only: true,
            ..Default::default()
        });
    }
    let mut found: Vec<StreamCandidate> = lines
        .iter()
        .filter(|l| l.starts_with("#EXT-X-MEDIA:"))
        .map(|l| attributes(l))
        .filter(|a| a.get("TYPE").map(String::as_str) == Some("AUDIO"))
        .filter_map(|a| {
            let url = a.get("URI").filter(|u| !u.is_empty())?.clone();
            let track_id = a.get("YT-EXT-AUDIO-CONTENT-ID").cloned();
            let same_track = track_id.as_ref().and_then(|id| known.iter().find(|k| k.audio_only && k.audio_track_id.as_ref() == Some(id)));
            // A video with one sound track calls it "Default", which is no name.
            let own_name = a.get("NAME").filter(|_| track_id.is_some()).cloned();
            let name = same_track.map(|k| k.audio_track_name.clone()).unwrap_or(own_name);
            let codec = a.get("GROUP-ID").and_then(|g| audio_codecs.get(g)).cloned();
            let bitrate = if codec.as_deref().is_some_and(|c| c.eq_ignore_ascii_case("mp4a.40.5")) { HE_AAC_BITRATE } else { AAC_LC_BITRATE };
            Some(StreamCandidate {
                url,
                format: "m3u8".into(),
                bitrate: Some(bitrate),
                audio_bitrate: Some(bitrate),
                audio_codec: codec,
                audio_only: true,
                audio_description: is_descriptive_track_name(name.as_deref()),
                audio_track_name: name,
                audio_is_default: same_track.map(|k| k.audio_is_default).unwrap_or_else(|| a.get("DEFAULT").map(String::as_str) == Some("YES")),
                audio_track_id: track_id,
                ..Default::default()
            })
        })
        .collect();
    found.extend(video);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASTER: &str = r#"#EXTM3U
#EXT-X-INDEPENDENT-SEGMENTS
#EXT-X-MEDIA:URI="https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/233/a-es",TYPE=AUDIO,GROUP-ID="233",LANGUAGE="es",NAME="Español - dubbed",YT-EXT-XTAGS="Cg8",YT-EXT-AUDIO-CONTENT-ID="es.3",YT-EXT-ABSOLUTE-LOUDNESS=-14.000,DEFAULT=NO,AUTOSELECT=YES
#EXT-X-MEDIA:URI="https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/234/a-es",TYPE=AUDIO,GROUP-ID="234",LANGUAGE="es",NAME="Español - dubbed",YT-EXT-AUDIO-CONTENT-ID="es.3",DEFAULT=NO,AUTOSELECT=YES
#EXT-X-MEDIA:URI="https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/234/a-en",TYPE=AUDIO,GROUP-ID="234",LANGUAGE="en",NAME="English, original",YT-EXT-AUDIO-CONTENT-ID="en.4",DEFAULT=YES,AUTOSELECT=YES
#EXT-X-MEDIA:URI="https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/234/a-ad",TYPE=AUDIO,GROUP-ID="234",LANGUAGE="en",NAME="English descriptive",YT-EXT-AUDIO-CONTENT-ID="en.5",DEFAULT=NO,AUTOSELECT=YES
#EXT-X-MEDIA:URI="https://manifest.googlevideo.com/api/manifest/hls_timedtext_playlist/x",TYPE=SUBTITLES,GROUP-ID="vtt",LANGUAGE="en",NAME="English English",DEFAULT=NO,AUTOSELECT=YES
#EXT-X-STREAM-INF:BANDWIDTH=309662,CODECS="avc1.4D4015,mp4a.40.5",RESOLUTION=426x240,FRAME-RATE=30,VIDEO-RANGE=SDR,AUDIO="233",SUBTITLES="vtt",CLOSED-CAPTIONS=NONE
https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/229/v
#EXT-X-STREAM-INF:BANDWIDTH=2941823,CODECS="vp09.00.40.08,mp4a.40.2",RESOLUTION=1920x1080,FRAME-RATE=29.97,VIDEO-RANGE=SDR,AUDIO="234",SUBTITLES="vtt",CLOSED-CAPTIONS=NONE
https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/614/v
#EXT-X-STREAM-INF:BANDWIDTH=700000,CODECS="avc1.4D401E,mp4a.40.2",RESOLUTION=640x360
https://manifest.googlevideo.com/api/manifest/hls_playlist/expire/1798032643/itag/93/muxed
"#;

    fn known_track(id: &str, name: &str, default: bool) -> StreamCandidate {
        StreamCandidate { audio_only: true, audio_track_id: Some(id.into()), audio_track_name: Some(name.into()), audio_is_default: default, ..Default::default() }
    }

    #[test]
    fn reads_quoted_and_plain_attributes() {
        let a = attributes(r#"#EXT-X-STREAM-INF:BANDWIDTH=309662,CODECS="avc1.4D4015,mp4a.40.5",RESOLUTION=426x240,AUDIO="233""#);
        assert_eq!(a["BANDWIDTH"], "309662");
        assert_eq!(a["CODECS"], "avc1.4D4015,mp4a.40.5");
        assert_eq!(a["RESOLUTION"], "426x240");
        assert_eq!(a["AUDIO"], "233");
        assert!(attributes("#EXTM3U").is_empty());
    }

    #[test]
    fn sound_tracks_take_their_names_from_the_plain_streams() {
        let known = [known_track("es.3", "Spanish", true), known_track("en.4", "English (United States) original", false)];
        let found = candidates(MASTER, &known);
        let audio: Vec<&StreamCandidate> = found.iter().filter(|s| s.audio_only).collect();
        assert_eq!(audio.len(), 4, "subtitles are not sound");
        assert_eq!((audio[0].audio_track_name.as_deref(), audio[0].audio_bitrate, audio[0].audio_codec.as_deref()), (Some("Spanish"), Some(48_000), Some("mp4a.40.5")));
        assert_eq!((audio[1].audio_bitrate, audio[1].audio_is_default), (Some(128_000), true));
        let original = audio[2].audio_track();
        assert!(original.original && original.language.as_deref() == Some("en") && !original.youtube_default);
        assert!(audio[2].url.ends_with("/a-en"));
        // Not among the plain streams: the playlist's own name and default.
        assert!(audio[3].audio_description && audio[3].audio_track_name.as_deref() == Some("English descriptive"));
    }

    #[test]
    fn picture_playlists_keep_size_and_codec_and_skip_ones_with_sound_inside() {
        let found = candidates(MASTER, &[]);
        let video: Vec<&StreamCandidate> = found.iter().filter(|s| s.video_only).collect();
        assert_eq!(video.len(), 2);
        assert_eq!((video[1].height, video[1].width, video[1].fps, video[1].bitrate), (Some(1080), Some(1920), Some(30), Some(2_941_823)));
        assert_eq!(video[1].video_codec.as_deref(), Some("vp09.00.40.08"));
        assert!(video[1].url.ends_with("/itag/614/v"));
        assert!(found.iter().all(|s| !s.url.ends_with("/muxed")));
    }

    #[test]
    fn a_single_unnamed_track_counts_as_the_original() {
        let master = "#EXTM3U\n#EXT-X-MEDIA:URI=\"https://m/a\",TYPE=AUDIO,GROUP-ID=\"234\",NAME=\"Default\",DEFAULT=YES,AUTOSELECT=YES\n";
        let found = candidates(master, &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].audio_track_name.is_none() && found[0].audio_track().original);
    }

    #[test]
    fn expiry_comes_from_the_address() {
        assert_eq!(expiry("https://manifest.googlevideo.com/api/manifest/hls_variant/expire/1798032643/ei/x"), Some(1_798_032_643));
        assert_eq!(expiry("https://manifest.googlevideo.com/api/manifest/hls_variant/ei/x"), None);
    }
}
