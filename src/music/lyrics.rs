//! Synced lyrics (opt-in: `[music] lyrics = true`). NetEase Cloud Music,
//! Kugou, QQ Music and LRCLIB are asked at the same time: whichever answers
//! with timed lines first wins, so one slow or blocked catalog never stalls
//! the rest.

#[derive(Clone, Debug, PartialEq)]
pub struct LyricLine {
    pub at_ms: u32,
    pub text: String,
}

use crate::events::{AppEvent, EventSender};
use crate::log;
use crate::net::{Net, url_encode};

/// A search hit must be this close to the track length to count.
const DURATION_SLACK_MS: u64 = 3_000;

/// When only the title is known (a cover, or an upload whose artist tag is the
/// channel), the length may differ from the release LRCLIB knows about. Past
/// this the timestamps drift too far to follow.
const TITLE_ONLY_SLACK_MS: u64 = 15_000;

/// Parses "[mm:ss]" / "[mm:ss.xx]" / "[mm:ss.xxx]" stamps (several per line
/// allowed). Lines without a valid stamp, like "[ar:...]", are ignored.
pub fn parse_lrc(s: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    let mut offset = 0i32;
    for raw in s.strip_prefix('\u{feff}').unwrap_or(s).lines() {
        if let Some(value) = raw.trim().strip_prefix("[offset:").and_then(|s| s.strip_suffix(']')) {
            if let Ok(ms) = value.trim().parse() {
                offset = ms;
            }
            continue;
        }
        let mut rest = raw;
        let mut stamps = Vec::new();
        while let Some(after) = rest.trim_start().strip_prefix('[') {
            let Some(end) = after.find(']') else { break };
            match parse_stamp(&after[..end]) {
                Some(ms) => stamps.push(ms),
                None => break,
            }
            rest = &after[end + 1..];
        }
        let text = rest.trim();
        out.extend(stamps.into_iter().map(|at_ms| LyricLine { at_ms, text: text.to_string() }));
    }
    out.sort_by_key(|l| l.at_ms);
    // Positive LRC offsets bring the text forward. Sort before clamping at zero.
    if offset != 0 {
        for line in &mut out {
            line.at_ms = (i64::from(line.at_ms) - i64::from(offset)).clamp(0, i64::from(u32::MAX)) as u32;
        }
    }
    out
}

fn parse_stamp(t: &str) -> Option<u32> {
    let (mm, rest) = t.split_once(':')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(mm.trim()) || rest.ends_with('.') {
        return None;
    }
    let mm: u32 = mm.trim().parse().ok()?;
    let (ss, frac) = rest.split_once('.').unwrap_or((rest, ""));
    if !digits(ss) {
        return None;
    }
    let ss: u32 = ss.parse().ok()?;
    if ss >= 60 || !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let frac_ms = match frac.len() {
        0 => 0,
        1 => frac.parse::<u32>().ok()? * 100,
        2 => frac.parse::<u32>().ok()? * 10,
        _ => frac[..3].parse::<u32>().ok()?,
    };
    let ms = u64::from(mm) * 60_000 + u64::from(ss) * 1000 + u64::from(frac_ms);
    u32::try_from(ms).ok()
}

/// The line being sung at `pos_ms`: the last one that has started.
pub fn current_line(lines: &[LyricLine], pos_ms: u64) -> Option<usize> {
    let n = lines.partition_point(|l| l.at_ms as u64 <= pos_ms);
    n.checked_sub(1)
}

/// What we know about a track when asking for its lyrics.
pub struct TrackQuery {
    pub key: (String, String),
    pub album: String,
    pub duration_ms: u64,
}

/// Fetches synced lyrics once in the background and sends
/// `AppEvent::Lyrics` (empty lines when there are none or on any error).
pub fn fetch(tx: EventSender, q: TrackQuery) {
    crate::net::spawn("lyrics", move || {
        log::debug(&format!("lyrics lookup: {:?} / {:?} / {} ms", q.key.0, q.key.1, q.duration_ms));
        let lines = lookup(&q).unwrap_or_else(|e| {
            log::debug(&format!("lyrics lookup failed: {e}"));
            Vec::new()
        });
        tx.send(AppEvent::Lyrics { key: q.key, lines });
    });
}

fn synced(v: &serde_json::Value) -> Option<Vec<LyricLine>> {
    let lines = parse_lrc(v.get("syncedLyrics")?.as_str()?);
    (!lines.is_empty()).then_some(lines)
}

/// Words that mark a bracketed part of a video title as noise, as in
/// "(Official Video)" or "[Lyrics]".
const TITLE_NOISE: [&str; 6] = ["official", "video", "audio", "lyric", "visuali", "remaster"];

fn strip_noise(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find(['(', '[']) {
        let close = if rest.as_bytes()[i] == b'(' { ')' } else { ']' };
        let Some(j) = rest[i..].find(close) else { break };
        let inner = rest[i + 1..i + j].to_lowercase();
        out.push_str(&rest[..i]);
        let short = inner.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "hd" | "4k" | "mv"));
        if !short && !TITLE_NOISE.iter().any(|w| inner.contains(w)) {
            out.push_str(&rest[i..=i + j]);
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Song and artist from a video-style title: "Artist - Song (Official
/// Video)" by channel "ArtistVEVO" becomes ("Song", "Artist"). Used for a
/// second search when the plain title and artist find nothing.
pub fn clean_terms(title: &str, artist: &str) -> (String, String) {
    let mut t = strip_noise(title);
    if let Some((left, _)) = t.split_once(" | ") {
        t = left.trim().to_string();
    }
    let mut a = artist.trim().trim_end_matches(" - Topic").to_string();
    if a.len() > 4 && a.to_ascii_lowercase().ends_with("vevo") {
        a.truncate(a.len() - 4);
        a = a.trim().to_string();
    }
    if let Some((left, right)) = [" - ", " – ", " — "].iter()
        .filter_map(|sep| t.split_once(sep))
        .min_by_key(|(left, _)| left.len())
    {
        a = left.trim().to_string();
        t = right.trim().to_string();
    }
    (t, a)
}

/// The title up to its first bracket: "是我不够好（电视剧…）" becomes
/// "是我不够好". Chinese releases often carry the show or film as a suffix
/// that LRCLIB does not, and it is not one of `TITLE_NOISE`.
fn title_core(t: &str) -> &str {
    let end = t.find(['(', '（', '[']).unwrap_or(t.len());
    t[..end].trim()
}

/// How far a hit's length is from the track's, in milliseconds.
fn length_gap(hit: &serde_json::Value, duration_ms: u64) -> f64 {
    let d = hit.get("duration").and_then(|d| d.as_f64()).unwrap_or(0.0) * 1000.0;
    (d - duration_ms as f64).abs()
}

/// The hit closest in length to the track, when one is close enough and has
/// synced lyrics. Ties keep LRCLIB's order. A zero duration means "unknown":
/// no length filter and no reordering.
fn pick(hits: &[serde_json::Value], duration_ms: u64, slack_ms: u64) -> Option<Vec<LyricLine>> {
    let mut near: Vec<&serde_json::Value> = hits
        .iter()
        .filter(|h| duration_ms == 0 || length_gap(h, duration_ms) <= slack_ms as f64)
        .collect();
    if duration_ms > 0 {
        near.sort_by(|a, b| length_gap(a, duration_ms).total_cmp(&length_gap(b, duration_ms)));
    }
    near.into_iter().find_map(synced)
}

/// Queries LRCLIB by title and, when known, artist. `artist` is `None` for the
/// last-resort title-only search; `slack_ms` is how far a hit's length may be.
fn search(
    net: &Net,
    title: &str,
    artist: Option<&str>,
    duration_ms: u64,
    slack_ms: u64,
) -> windows::core::Result<Vec<LyricLine>> {
    let url = match artist {
        Some(a) => format!(
            "https://lrclib.net/api/search?artist_name={}&track_name={}",
            url_encode(a),
            url_encode(title)
        ),
        None => format!(
            "https://lrclib.net/api/search?track_name={}",
            url_encode(title)
        ),
    };
    let Some(serde_json::Value::Array(hits)) = net.json(&url)? else {
        return Ok(Vec::new());
    };
    Ok(pick(&hits, duration_ms, slack_ms).unwrap_or_default())
}

fn lrclib_lookup(net: &Net, q: &TrackQuery) -> windows::core::Result<Vec<LyricLine>> {
    let (title, artist) = (&q.key.0, &q.key.1);
    let base = "https://lrclib.net/api";
    let exact = format!(
        "{base}/get?artist_name={}&track_name={}&album_name={}&duration={}",
        url_encode(artist),
        url_encode(title),
        url_encode(&q.album),
        q.duration_ms / 1000
    );
    if let Some(lines) = net.json(&exact)?.as_ref().and_then(synced) {
        return Ok(lines);
    }
    let found = search(net, title, Some(artist.as_str()), q.duration_ms, DURATION_SLACK_MS)?;
    if !found.is_empty() {
        return Ok(found);
    }
    let (t, a) = clean_terms(title, artist);
    if !t.is_empty() && (t.as_str(), a.as_str()) != (title.as_str(), artist.as_str()) {
        let found = search(net, &t, Some(a.as_str()), q.duration_ms, DURATION_SLACK_MS)?;
        if !found.is_empty() {
            return Ok(found);
        }
    }
    // Last resort: the same song under another artist. Covers and uploads
    // tagged with the channel name never match the original's artist, but the
    // words are the same; only a close length is accepted.
    let by_title = if t.is_empty() { title.as_str() } else { t.as_str() };
    let found = search(net, by_title, None, q.duration_ms, TITLE_ONLY_SLACK_MS)?;
    if !found.is_empty() {
        return Ok(found);
    }
    // Some releases keep a bracketed show or film name in the title, which
    // the exact title search above cannot match.
    let core = title_core(by_title);
    if core.is_empty() || core == by_title {
        return Ok(found);
    }
    search(net, core, None, q.duration_ms, TITLE_ONLY_SLACK_MS)
}

/// Searches carried out against the fallback catalogs, in order: the plain
/// title and artist, the video-cleaned pair, the title alone, and the title
/// without a bracketed show name. The artist is empty for title-only searches
/// (any artist may sing the same words), and the slack is how far a hit's
/// length may be from the track's.
fn queries(q: &TrackQuery) -> Vec<(String, String, u64)> {
    let (title, artist) = (&q.key.0, &q.key.1);
    let (t, a) = clean_terms(title, artist);
    let by_title = if t.is_empty() { title.as_str() } else { t.as_str() };
    let core = title_core(by_title);
    let mut out = vec![(format!("{title} {artist}").trim().to_string(), artist.clone(), DURATION_SLACK_MS)];
    if !t.is_empty() && (t.as_str(), a.as_str()) != (title.as_str(), artist.as_str()) {
        out.push((format!("{t} {a}").trim().to_string(), a, DURATION_SLACK_MS));
    }
    out.push((by_title.to_string(), String::new(), TITLE_ONLY_SLACK_MS));
    if !core.is_empty() && core != by_title {
        out.push((core.to_string(), String::new(), TITLE_ONLY_SLACK_MS));
    }
    out
}

/// Placeholders a catalog returns in place of lyrics.
const LRC_PLACEHOLDERS: [&str; 4] = ["暂无歌词", "純音樂", "纯音乐", "请您欣赏"];

/// Lyric requests one catalog may spend on a track across all its queries,
/// so a song with no lyrics anywhere does not turn into a request storm.
const MAX_LYRIC_FETCHES: usize = 6;

/// Kugou files one lookup may try across all its queries.
const MAX_KUGOU_FILES: usize = 4;

/// Kugou offers several lyric files per song; the first timed one wins.
const MAX_KUGOU_CANDIDATES: usize = 2;

/// QQ Music lyric fetches one lookup may spend across all its queries.
const MAX_QQ_FETCHES: usize = 4;

/// One search result from a fallback catalog.
struct Hit {
    /// What the catalog's lyric endpoint needs: NetEase's song id or Kugou's file hash.
    key: String,
    artist: String,
    /// Zero when the catalog did not say.
    duration_ms: u64,
}

/// Timed lines from LRC text; blanks and "暂无歌词" placeholders count as none.
fn timed_lines(lrc: &str) -> Option<Vec<LyricLine>> {
    if LRC_PLACEHOLDERS.iter().any(|p| lrc.contains(p)) {
        return None;
    }
    let lines = parse_lrc(lrc);
    (!lines.is_empty()).then_some(lines)
}

/// Whether a catalog's artist credit names the track's artist. Covers
/// "G.E.M.邓紫棋" for "邓紫棋" and duets credited as "A/B".
fn artist_matches(credit: &str, artist: &str) -> bool {
    let want = artist.trim().to_lowercase();
    if want.is_empty() {
        return false;
    }
    credit
        .split(['/', '、', ',', '，', '&'])
        .map(|name| name.trim().to_lowercase())
        .filter(|name| name.chars().count() >= 2)
        .any(|name| name == want || name.contains(&want) || want.contains(&name))
}

/// Hits close enough in length, the artist's own recordings first and then
/// the closest length. Stable, so the catalog's order stands otherwise.
fn order_hits<'a>(hits: &'a [Hit], artist: &str, duration_ms: u64, slack_ms: u64) -> Vec<&'a Hit> {
    let gap = |d: u64| if duration_ms == 0 || d == 0 { 0 } else { d.abs_diff(duration_ms) };
    let mut out: Vec<&Hit> = hits
        .iter()
        .filter(|h| duration_ms == 0 || h.duration_ms == 0 || h.duration_ms.abs_diff(duration_ms) <= slack_ms)
        .collect();
    out.sort_by(|a, b| {
        let rank = |h: &Hit| !artist_matches(&h.artist, artist);
        rank(*a).cmp(&rank(*b)).then_with(|| gap(a.duration_ms).cmp(&gap(b.duration_ms)))
    });
    out
}

fn netease_hits(root: &serde_json::Value) -> Vec<Hit> {
    let Some(songs) = root.pointer("/result/songs").and_then(|s| s.as_array()) else {
        return Vec::new();
    };
    songs
        .iter()
        .filter_map(|s| {
            let artist = s
                .get("artists")?
                .as_array()?
                .iter()
                .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                .collect::<Vec<_>>()
                .join("/");
            Some(Hit {
                key: s.get("id")?.as_u64()?.to_string(),
                artist,
                duration_ms: s.get("duration").and_then(|d| d.as_u64()).unwrap_or(0),
            })
        })
        .collect()
}

/// NetEase Cloud Music's public search: free-text words, no login.
fn netease_search(net: &Net, words: &str) -> windows::core::Result<Vec<Hit>> {
    let url = format!(
        "https://music.163.com/api/search/get/web?s={}&type=1&limit=10&offset=0",
        url_encode(words)
    );
    Ok(net.json(&url)?.map(|root| netease_hits(&root)).unwrap_or_default())
}

/// NetEase's LRC for one song id, when it has timed lyrics.
fn netease_lines(net: &Net, id: &str) -> windows::core::Result<Option<Vec<LyricLine>>> {
    let url = format!("https://music.163.com/api/song/lyric?id={id}&lv=-1&kv=-1&tv=-1");
    Ok(net
        .json(&url)?
        .as_ref()
        .and_then(|v| v.pointer("/lrc/lyric"))
        .and_then(|l| l.as_str())
        .and_then(timed_lines))
}

fn netease_lookup(net: &Net, q: &TrackQuery) -> windows::core::Result<Vec<LyricLine>> {
    let mut left = MAX_LYRIC_FETCHES;
    for (words, artist, slack_ms) in queries(q) {
        let hits = netease_search(net, &words)?;
        for hit in order_hits(&hits, &artist, q.duration_ms, slack_ms) {
            if left == 0 {
                return Ok(Vec::new());
            }
            left -= 1;
            if let Some(lines) = netease_lines(net, &hit.key)? {
                return Ok(lines);
            }
        }
    }
    Ok(Vec::new())
}

fn kugou_hits(v: &serde_json::Value) -> Vec<Hit> {
    let Some(songs) = v.pointer("/data/lists").and_then(|l| l.as_array()) else {
        return Vec::new();
    };
    songs
        .iter()
        .filter_map(|s| {
            Some(Hit {
                key: s.get("FileHash")?.as_str()?.to_string(),
                artist: s.get("SingerName").and_then(|a| a.as_str()).unwrap_or("").to_string(),
                // Kugou reports seconds here.
                duration_ms: s.get("Duration").and_then(|d| d.as_u64()).unwrap_or(0) * 1000,
            })
        })
        .collect()
}

/// Kugou's public song search: free-text words, no login.
fn kugou_search(net: &Net, words: &str) -> windows::core::Result<Vec<Hit>> {
    let url = format!(
        "https://songsearch.kugou.com/song_search_v2?keyword={}&page=1&pagesize=10&platform=WebFilter&userid=0&clientver=2000&iscorrection=1&privilege_filter=0",
        url_encode(words)
    );
    Ok(net.json(&url)?.map(|v| kugou_hits(&v)).unwrap_or_default())
}

/// Standard base64, padded or not, as Kugou's lyric download returns it.
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0u32;
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\r' | b'\n' | b' ' | b'\t' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Kugou's lyric lookup takes two calls: candidates for a file hash, then the
/// chosen candidate's LRC in base64. The first candidate with timed words wins.
fn kugou_lines(net: &Net, words: &str, hit: &Hit) -> windows::core::Result<Option<Vec<LyricLine>>> {
    let ask = format!(
        "https://krcs.kugou.com/search?ver=1&man=yes&client=mobi&keyword={}&hash={}&duration={}",
        url_encode(words),
        url_encode(&hit.key),
        hit.duration_ms
    );
    let Some(found) = net.json(&ask)? else { return Ok(None) };
    let Some(cands) = found.get("candidates").and_then(|c| c.as_array()) else { return Ok(None) };
    for cand in cands.iter().take(MAX_KUGOU_CANDIDATES) {
        let id = cand.get("id").and_then(|v| v.as_str().map(str::to_string).or_else(|| v.as_u64().map(|n| n.to_string())));
        let (Some(id), Some(key)) = (id, cand.get("accesskey").and_then(|v| v.as_str())) else { continue };
        let url = format!(
            "https://krcs.kugou.com/download?ver=1&client=pc&id={}&accesskey={}&fmt=lrc&charset=utf8",
            url_encode(&id),
            url_encode(key)
        );
        let Some(body) = net.json(&url)? else { continue };
        let Some(encoded) = body.get("content").and_then(|c| c.as_str()) else { continue };
        let Some(bytes) = base64_decode(encoded) else { continue };
        if let Some(lines) = timed_lines(&String::from_utf8_lossy(&bytes)) {
            return Ok(Some(lines));
        }
    }
    Ok(None)
}

fn kugou_lookup(net: &Net, q: &TrackQuery) -> windows::core::Result<Vec<LyricLine>> {
    let mut left = MAX_KUGOU_FILES;
    for (words, artist, slack_ms) in queries(q) {
        let hits = kugou_search(net, &words)?;
        for hit in order_hits(&hits, &artist, q.duration_ms, slack_ms) {
            if left == 0 {
                return Ok(Vec::new());
            }
            left -= 1;
            if let Some(lines) = kugou_lines(net, &words, hit)? {
                return Ok(lines);
            }
        }
    }
    Ok(Vec::new())
}

/// Some catalogs (QQ Music) HTML-encode quotes and ampersands in LRC text.
fn html_unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(end) = after.find(';') else {
            out.push('&');
            rest = after;
            continue;
        };
        let entity = &after[..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            e if e.starts_with("#x") || e.starts_with("#X") => u32::from_str_radix(&e[2..], 16).ok().and_then(char::from_u32),
            e if e.starts_with('#') => e[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        };
        match decoded {
            Some(ch) => {
                out.push(ch);
                rest = &after[end + 1..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn qq_hits(v: &serde_json::Value) -> Vec<Hit> {
    let Some(songs) = v.pointer("/data/song/list").and_then(|l| l.as_array()) else {
        return Vec::new();
    };
    songs
        .iter()
        .filter_map(|s| {
            let key = s.get("mid")?.as_str()?;
            if key.is_empty() {
                return None;
            }
            let artist = s
                .get("singer")?
                .as_array()?
                .iter()
                .filter_map(|a| a.get("name").and_then(|n| n.as_str()))
                .collect::<Vec<_>>()
                .join("/");
            Some(Hit {
                key: key.to_string(),
                artist,
                // QQ Music reports seconds here.
                duration_ms: s.get("interval").and_then(|d| d.as_u64()).unwrap_or(0) * 1000,
            })
        })
        .collect()
}

/// QQ Music's public song search: free-text words, no login.
fn qq_search(net: &Net, words: &str) -> windows::core::Result<Vec<Hit>> {
    let url = format!(
        "https://c.y.qq.com/soso/fcgi-bin/client_search_cp?w={}&format=json&p=1&n=10&cr=1&new_json=1",
        url_encode(words)
    );
    Ok(net.json(&url)?.map(|v| qq_hits(&v)).unwrap_or_default())
}

/// Timed lines from QQ Music's lyric answer, when the request succeeded.
fn qq_timed_lines(v: &serde_json::Value) -> Option<Vec<LyricLine>> {
    if v.get("retcode").and_then(|c| c.as_i64()).unwrap_or(-1) != 0 {
        return None;
    }
    let lyric = v.get("lyric")?.as_str()?;
    timed_lines(&html_unescape(lyric))
}

/// QQ Music refuses lyric calls without a y.qq.com Referer.
fn qq_lines(net: &Net, mid: &str) -> windows::core::Result<Option<Vec<LyricLine>>> {
    let url = format!(
        "https://c.y.qq.com/lyric/fcgi-bin/fcg_query_lyric_new.fcg?songmid={}&format=json&nobase64=1",
        url_encode(mid)
    );
    let Some(body) = net.json_with_referer(&url, "https://y.qq.com/")? else { return Ok(None) };
    Ok(qq_timed_lines(&body))
}

fn qq_lookup(net: &Net, q: &TrackQuery) -> windows::core::Result<Vec<LyricLine>> {
    let mut left = MAX_QQ_FETCHES;
    for (words, artist, slack_ms) in queries(q) {
        let hits = qq_search(net, &words)?;
        for hit in order_hits(&hits, &artist, q.duration_ms, slack_ms) {
            if left == 0 {
                return Ok(Vec::new());
            }
            left -= 1;
            if let Some(lines) = qq_lines(net, &hit.key)? {
                return Ok(lines);
            }
        }
    }
    Ok(Vec::new())
}

/// Synced lyrics for a track: all four catalogs are asked at once on threads
/// of their own, and the first one to answer with timed lines wins. A catalog
/// that stalls or fails never holds back the others; when no catalog finds
/// words but at least one failed or timed out, the round is tried once more
/// rather than caching a false "no lyrics".
struct Round {
    lines: Vec<LyricLine>,
    unsettled: bool,
}

fn lookup_round(q: &TrackQuery) -> windows::core::Result<Round> {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    const LOOKUP_WAIT: Duration = Duration::from_secs(8);
    let sources: [(&'static str, fn(&Net, &TrackQuery) -> windows::core::Result<Vec<LyricLine>>); 4] = [
        ("netease", netease_lookup),
        ("kugou", kugou_lookup),
        ("lrclib", lrclib_lookup),
        ("qqmusic", qq_lookup),
    ];
    let mut pending = sources.len();
    let mut unsettled = false;
    let (tx, rx) = mpsc::channel();
    for (name, source) in sources {
        let tx = tx.clone();
        let q = TrackQuery { key: q.key.clone(), album: q.album.clone(), duration_ms: q.duration_ms };
        crate::net::spawn("lyrics-source", move || {
            let result = Net::new().and_then(|net| source(&net, &q));
            let _ = tx.send((name, result));
        });
    }
    drop(tx);
    let deadline = Instant::now() + LOOKUP_WAIT;
    while pending > 0 {
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok((name, Ok(found))) if !found.is_empty() => {
                log::debug(&format!("lyrics source {name} found {} lines", found.len()));
                return Ok(Round { lines: found, unsettled: false });
            }
            Ok((_, Ok(_))) => {}
            Ok((name, Err(e))) => {
                unsettled = true;
                log::debug(&format!("lyrics source {name} failed: {e}"));
            }
            Err(_) => {
                unsettled = true;
                log::debug("lyrics lookup timed out");
                break;
            }
        }
        pending -= 1;
    }
    Ok(Round { lines: Vec::new(), unsettled })
}

fn lookup(q: &TrackQuery) -> windows::core::Result<Vec<LyricLine>> {
    let first = lookup_round(q)?;
    if !first.lines.is_empty() || !first.unsettled {
        return Ok(first.lines);
    }
    log::debug("lyrics lookup unsettled; retrying once");
    let second = lookup_round(q)?;
    Ok(second.lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_titles_are_cleaned_into_song_and_artist() {
        let c = |t: &str, a: &str| clean_terms(t, a);
        assert_eq!(c("Ariana Grande - 7 rings (Official Video)", "ArianaGrandeVevo"), ("7 rings".into(), "Ariana Grande".into()));
        assert_eq!(c("Blinding Lights [Official Audio]", "The Weeknd - Topic"), ("Blinding Lights".into(), "The Weeknd".into()));
        assert_eq!(c("Dark Romance | Playlist", "Beautii"), ("Dark Romance".into(), "Beautii".into()));
        assert_eq!(c("Yesterday", "The Beatles"), ("Yesterday".into(), "The Beatles".into()));
    }

    fn l(at_ms: u32, text: &str) -> LyricLine {
        LyricLine { at_ms, text: text.into() }
    }

    #[test]
    fn parses_multiple_stamps_per_line() {
        let v = parse_lrc("[00:12.50][01:02]Chorus\n[00:05.1] Verse one ");
        assert_eq!(v, [l(5_100, "Verse one"), l(12_500, "Chorus"), l(62_000, "Chorus")]);
    }

    #[test]
    fn ignores_metadata_tags() {
        let v = parse_lrc("[ar:Someone]\n[ti:Song]\n[length: 03:20]\n[00:01.00]Hi\nno stamp here");
        assert_eq!(v, [l(1_000, "Hi")]);
    }

    #[test]
    fn stamps_outside_the_timeline_do_not_wrap_to_the_start() {
        let v = parse_lrc("[71582:47.295]last\n[71582:47.296]overflow\n[00:01]first");
        assert_eq!(v, [l(1_000, "first"), l(u32::MAX, "last")]);
        assert_eq!(parse_stamp("4294967295:59"), None);
    }

    #[test]
    fn three_digit_fractions_are_milliseconds() {
        assert_eq!(parse_lrc("[00:01.250]x"), [l(1_250, "x")]);
    }

    #[test]
    fn current_line_before_first_is_none() {
        let v = [l(5_000, "a"), l(9_000, "b")];
        assert_eq!(current_line(&v, 4_999), None);
        assert_eq!(current_line(&[], 10), None);
    }

    #[test]
    fn current_line_picks_last_started() {
        let v = [l(5_000, "a"), l(9_000, "b"), l(12_000, "c")];
        assert_eq!(current_line(&v, 5_000), Some(0));
        assert_eq!(current_line(&v, 11_999), Some(1));
        assert_eq!(current_line(&v, 99_000), Some(2));
    }

    #[test]
    fn a_bom_does_not_hide_the_first_line() {
        let lines = parse_lrc("\u{feff}[00:01]one\r\n[00:02]two");
        assert_eq!(lines, [l(1000, "one"), l(2000, "two")]);
    }

    #[test]
    fn repeated_stamps_with_spaces_share_the_same_text() {
        let lines = parse_lrc("[00:07] \t[00:03] Chorus\n[00:09] [Outro]");
        assert_eq!(lines, [l(3000, "Chorus"), l(7000, "Chorus"), l(9000, "[Outro]")]);
    }

    #[test]
    fn only_digits_make_up_a_timestamp() {
        for bad in ["+1:02", "01:+2", "1:02.", "1:2.3x", "01:60", "01:12.３"] {
            assert_eq!(parse_stamp(bad), None, "{bad}");
        }
        assert_eq!(parse_stamp("1:02.3456"), Some(62_345));
    }

    #[test]
    fn an_offset_applies_to_the_whole_track_even_after_the_first_verse() {
        assert_eq!(parse_lrc("[00:01]one\n[offset:+250]\n[00:02]two"), [l(750, "one"), l(1750, "two")]);
        assert_eq!(parse_lrc("[offset:-500]\n[00:01]one"), [l(1500, "one")]);
        assert_eq!(parse_lrc("[offset:bad]\n[00:01]one"), [l(1000, "one")]);
        assert_eq!(parse_lrc("[offset:1500]\n[00:01]one"), [l(0, "one")]);
    }

    #[test]
    fn the_last_line_at_zero_wins_after_an_offset() {
        let lines = parse_lrc("[offset:2000]\n[00:02]b\n[00:01]a\n[00:03]c");
        assert_eq!(current_line(&lines, 0), Some(1));
        assert_eq!(lines[1].text, "b");
        assert_eq!(current_line(&lines, 1000), Some(2));
        assert_eq!(current_line(&lines, 999), Some(1));
        assert_eq!(parse_lrc("[offset:-1]\n[71582:47.295]x"), [l(u32::MAX, "x")]);
    }

    #[test]
    fn short_video_markers_only_match_whole_words() {
        assert_eq!(strip_noise("Song (Birthday Mix) [HD]"), "Song (Birthday Mix)");
        assert_eq!(strip_noise("Song (Nightdrive) [4K MV]"), "Song (Nightdrive)");
        assert_eq!(strip_noise("Song [Official Visualizer]"), "Song");
    }

    #[test]
    fn a_later_hyphen_in_a_track_name_does_not_replace_the_artist() {
        let (song, artist) = clean_terms("Ada — June - Live (Official Audio)", "channel");
        assert_eq!(artist, "Ada");
        assert_eq!(song, "June - Live");
    }

    #[test]
    fn a_suffix_without_an_artist_does_not_make_the_query_empty() {
        assert_eq!(clean_terms("Song [HD]", "VEVO"), ("Song".into(), "VEVO".into()));
        assert_eq!(clean_terms("Song", "AdaVeVo"), ("Song".into(), "Ada".into()));
        assert_eq!(clean_terms("Song", "Ada - Topic"), ("Song".into(), "Ada".into()));
    }

    #[test]
    fn a_bracketed_suffix_is_dropped_for_the_last_search() {
        assert_eq!(title_core("是我不够好（电视剧《第二次20岁》片尾曲）"), "是我不够好");
        assert_eq!(title_core("Song (Live)"), "Song");
        assert_eq!(title_core("Plain"), "Plain");
    }

    fn hit(artist: &str, duration_s: f64, lrc: Option<&str>) -> serde_json::Value {
        serde_json::json!({
            "artistName": artist,
            "duration": duration_s,
            "syncedLyrics": lrc,
        })
    }

    #[test]
    fn title_only_search_takes_the_closest_length() {
        let hits = [
            hit("someone", 260.0, Some("[00:01.00]another song")),
            hit("雷雨心", 203.0, Some("[00:27.31]时间一转眼就过去了三年")),
        ];
        let got = pick(&hits, 205_000, TITLE_ONLY_SLACK_MS).expect("a hit");
        assert_eq!(got[0].text, "时间一转眼就过去了三年");
    }

    #[test]
    fn title_only_search_rejects_a_length_far_off() {
        let hits = [hit("someone", 260.0, Some("[00:01.00]another song"))];
        assert!(pick(&hits, 203_000, TITLE_ONLY_SLACK_MS).is_none());
    }

    #[test]
    fn a_hit_without_synced_lyrics_is_skipped() {
        let hits = [hit("a", 203.0, None), hit("b", 204.0, Some("[00:01.00]words"))];
        assert_eq!(pick(&hits, 203_000, DURATION_SLACK_MS).unwrap()[0].text, "words");
    }

    #[test]
    fn no_duration_means_no_length_filter() {
        let hits = [hit("a", 999.0, Some("[00:01.00]words"))];
        assert!(pick(&hits, 0, DURATION_SLACK_MS).is_some());
    }

    fn catalog_hit(artist: &str, duration_ms: u64) -> Hit {
        Hit { key: String::new(), artist: artist.into(), duration_ms }
    }

    #[test]
    fn base64_decodes_kugou_lyrics_and_rejects_garbage() {
        assert_eq!(base64_decode("WzAwOjAxXWhp"), Some(b"[00:01]hi".to_vec()));
        assert_eq!(base64_decode("WzAw\nOjAx\r\nXWhp"), Some(b"[00:01]hi".to_vec()));
        assert_eq!(base64_decode("!!"), None);
    }

    #[test]
    fn placeholders_and_blanks_are_not_lyrics() {
        assert!(timed_lines("[00:00.00]暂无歌词").is_none());
        assert!(timed_lines("[00:00.00] 純音樂，請您欣賞").is_none());
        assert!(timed_lines("no stamps here").is_none());
        assert_eq!(timed_lines("[00:12.00]第一句").unwrap()[0].text, "第一句");
    }

    #[test]
    fn artist_credits_match_across_scripts_and_duets() {
        assert!(artist_matches("G.E.M.邓紫棋", "邓紫棋"));
        assert!(artist_matches("周杰伦/费玉清", "费玉清"));
        assert!(artist_matches("RAiNBOW计划、雷雨心", "雷雨心"));
        assert!(!artist_matches("蔡健雅", "雷雨心"));
        assert!(!artist_matches("", "锦零"));
        assert!(!artist_matches("A", "A"));
    }

    #[test]
    fn catalog_hits_prefer_the_named_artist_then_the_closest_length() {
        let hits = [
            catalog_hit("someone", 203_000),
            catalog_hit("雷雨心", 260_000),
            catalog_hit("雷雨心", 204_000),
            catalog_hit("x", 9_999_000),
        ];
        let got: Vec<u64> = order_hits(&hits, "雷雨心", 203_500, 3_000).iter().map(|h| h.duration_ms).collect();
        assert_eq!(got, [204_000, 203_000]);
        // Unknown length: nothing is ruled out, and the catalog's order stands.
        let all: Vec<u64> = order_hits(&hits, "", 0, 3_000).iter().map(|h| h.duration_ms).collect();
        assert_eq!(all, [203_000, 260_000, 204_000, 9_999_000]);
    }

    #[test]
    fn netease_hits_read_id_artists_and_length() {
        let root = serde_json::json!({
            "result": { "songs": [
                { "id": 1972730252u64, "name": "滴滴哒", "duration": 197653, "artists": [{ "name": "王梓钰" }] },
                { "id": 5u64, "name": "no artists" },
            ]}
        });
        let hits = netease_hits(&root);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].key.as_str(), hits[0].artist.as_str(), hits[0].duration_ms), ("1972730252", "王梓钰", 197_653));
        assert!(netease_hits(&serde_json::json!({ "code": 200 })).is_empty());
    }

    #[test]
    fn kugou_hits_read_hash_artist_and_seconds() {
        let body = serde_json::json!({
            "data": { "lists": [
                { "FileHash": "7BE34758936C150E47ECB50B84BFF2DF", "SingerName": "锦零", "SongName": "鹿鸣呦呦", "Duration": 217 },
            ]}
        });
        let hits = kugou_hits(&body);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].key.as_str(), hits[0].artist.as_str(), hits[0].duration_ms), ("7BE34758936C150E47ECB50B84BFF2DF", "锦零", 217_000));
    }

    #[test]
    fn qq_hits_read_mid_artists_and_seconds() {
        let body = serde_json::json!({
            "code": 0,
            "data": { "song": { "list": [
                { "mid": "002NkERn2LNVI4", "name": "Faded", "singer": [{ "name": "Alan Walker" }], "interval": 212 },
                { "mid": "", "name": "no mid", "singer": [], "interval": 1 },
            ]}}
        });
        let hits = qq_hits(&body);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].key.as_str(), hits[0].artist.as_str(), hits[0].duration_ms), ("002NkERn2LNVI4", "Alan Walker", 212_000));
        assert!(qq_hits(&serde_json::json!({ "code": 0 })).is_empty());
    }

    #[test]
    fn qq_lyrics_decode_entities_and_skip_errors() {
        let body = serde_json::json!({
            "retcode": 0,
            "lyric": "[00:01.00]Don&apos;t &amp; &#39;go&#x27;\n[00:02.00]下一句"
        });
        let lines = qq_timed_lines(&body).expect("lyrics");
        assert_eq!(lines[0], l(1_000, "Don't & 'go'"));
        assert_eq!(lines[1], l(2_000, "下一句"));
        assert!(qq_timed_lines(&serde_json::json!({ "retcode": -1310 })).is_none());
        assert_eq!(html_unescape("plain & unknown &amp; more"), "plain & unknown & more");
    }

    #[test]
    fn fallback_queries_start_with_title_and_artist_and_end_title_only() {
        let q = TrackQuery {
            key: ("晴天".into(), "周杰伦".into()),
            album: String::new(),
            duration_ms: 269_000,
        };
        let qs = queries(&q);
        assert_eq!(qs[0], ("晴天 周杰伦".to_string(), "周杰伦".to_string(), DURATION_SLACK_MS));
        assert_eq!(qs[1], ("晴天".to_string(), String::new(), TITLE_ONLY_SLACK_MS));
        let video = TrackQuery {
            key: ("Ariana Grande - 7 rings (Official Video)".into(), "ArianaGrandeVevo".into()),
            album: String::new(),
            duration_ms: 0,
        };
        let qs = queries(&video);
        assert_eq!(qs[1], ("7 rings Ariana Grande".to_string(), "Ariana Grande".to_string(), DURATION_SLACK_MS));
        assert_eq!(qs[2], ("7 rings".to_string(), String::new(), TITLE_ONLY_SLACK_MS));
    }
}

#[cfg(test)]
mod live {
    use super::*;

    /// Network check, run by hand: `cargo test live_lookup -- --ignored`.
    #[test]
    #[ignore]
    fn live_lookup_finds_a_well_known_song() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let q = TrackQuery {
            key: ("Bohemian Rhapsody".into(), "Queen".into()),
            album: "A Night at the Opera".into(),
            duration_ms: 354_000,
        };
        let lines = lookup(&q).expect("request works");
        assert!(lines.len() > 20, "got {} lines", lines.len());
    }

    /// A cover missing from LRCLIB: the artist never matches, so only the
    /// title-only fallback can find the original's words.
    #[test]
    #[ignore]
    fn live_lookup_falls_back_to_the_title_for_a_cover() {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        }
        let q = TrackQuery {
            key: ("记念".into(), "雨诺Yoki".into()),
            album: "记念".into(),
            duration_ms: 203_000,
        };
        let lines = lookup(&q).expect("request works");
        assert!(!lines.is_empty(), "no lyrics for the cover");
    }
}
