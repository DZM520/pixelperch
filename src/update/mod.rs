//! Updates from the project's releases on GitHub: looked for every ten
//! minutes, fetched, and put in place when the user says so. Nothing is run
//! that isn't signed with the project's own key. The copy from the Microsoft
//! Store does none of this: the Store updates it.

pub mod offer;

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use crate::i18n::tr;
use crate::config::data_dir;
use crate::setup::install;
use crate::events::{AppEvent, EventSender};
use crate::log;
use crate::net::{self, Net};
use crate::store::STORE;
use crate::window::tray::TrayCommand;
use offer::{Found, Offer};

pub const PAGE: &str = "https://github.com/huuohuo/lumenperch";
/// Latest release page for this custom build (updates are installed by hand).
pub const RELEASES: &str = "https://github.com/huuohuo/lumenperch/releases/latest";
/// Where the newest release keeps its files. Set while building to try
/// updates without GitHub.
const FEED: &str = match option_env!("LUMENPERCH_FEED") {
    Some(f) => f,
    None => "https://github.com/huuohuo/lumenperch/releases/latest/download/",
};
/// The build stamped into the binary by CI (`build-N` from GitHub Actions).
/// Local builds have no number and only check by hand without nagging.
const BUILD: &str = match option_env!("LUMENPERCH_BUILD") {
    Some(s) => s,
    None => "",
};
/// Static manifest written by the release workflow, served from GitHub Pages
/// and carried as a release asset. Avoids the unauthenticated API limit.
const VERSION_FILE: &str = "version.json";
/// Fallback when an older release has no `version.json`; unauthenticated API.
const OWN_RELEASES: &str = "https://api.github.com/repos/huuohuo/lumenperch/releases/latest";
/// The patched build asks at most every six hours, and on demand.
const MANUAL_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// Each kind of PC fetches its own; x64's names are the ones there always were.
const SETUP: &str = if cfg!(target_arch = "aarch64") { "LumenPerch-Setup-arm64.exe" } else { "LumenPerch-Setup.exe" };
const OFFER: &str = if cfg!(target_arch = "aarch64") { "update-arm64.json" } else { "update.json" };
const EVERY: Duration = Duration::from_secs(60 * 60);
/// After signing in, the network takes a moment.
const FIRST: Duration = Duration::from_secs(20);
/// This build carries local changes the official setup doesn't know about
/// (`offset_x`/`offset_y` and the reset icon, the extra lyric sources, the
/// Chinese place lookup, the smoother animation). An official setup put in
/// its place can't read that config and drops every setting, so this build
/// never looks for or installs an official update.
pub const PATCHED: bool = true;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Status {
    #[default]
    Unknown,
    Looking,
    Latest,
    /// Locally patched build: the official updater is off.
    Patched,
    /// A newer `build-N` release exists on this fork; the user installs it by hand.
    Newer(String),
    /// Fetched; it can be put in place.
    Ready(Offer),
    Trouble,
}

thread_local! {
    /// The looking thread, and whether it looks by itself.
    static THREAD: RefCell<Option<(bool, Sender<()>)>> = const { RefCell::new(None) };
    static TO_APP: RefCell<Option<EventSender>> = const { RefCell::new(None) };
    static STATUS: RefCell<Status> = const { RefCell::new(Status::Patched) };
}

fn folder() -> PathBuf {
    data_dir().join("update")
}

/// UI thread: starts looking, or only when asked to (`by_itself` off).
pub fn sync(by_itself: bool, tx: &EventSender) {
    // The Store's copy needs it too, to start again after a restore.
    TO_APP.set(Some(tx.clone()));
    if STORE {
        STATUS.set(Status::Patched);
        return;
    }
    if PATCHED {
        THREAD.with_borrow_mut(|t| {
            if t.is_some() {
                return;
            }
            let (ask, asked) = channel();
            let tx = tx.clone();
            net::spawn("update", move || run_manual(&tx, &asked, by_itself));
            *t = Some((by_itself, ask));
        });
        return;
    }
    THREAD.with_borrow_mut(|t| {
        if t.as_ref().is_some_and(|(b, _)| *b == by_itself) {
            return;
        }
        let (ask, asked) = channel();
        let tx = tx.clone();
        net::spawn("update", move || run(&tx, &asked, by_itself));
        // The one before ends as its sender goes.
        *t = Some((by_itself, ask));
    });
}

/// Where things stand, for the Settings window.
pub fn status() -> Status {
    STATUS.with_borrow(Clone::clone)
}

/// The user wants to know now. On this patched build automatic updates are
/// off, so the button opens this repository's Releases page instead.
pub fn check_now() {
    if PATCHED {
        if matches!(status(), Status::Newer(_)) {
            #[cfg(not(test))]
            crate::controls::system::open(RELEASES);
            return;
        }
        let sent = THREAD.with_borrow(|t| t.as_ref().is_some_and(|(_, ask)| ask.send(()).is_ok()));
        if sent {
            STATUS.set(Status::Looking);
        }
        return;
    }
    if STORE {
        return crate::controls::system::open("ms-windows-store://downloadsandupdates");
    }
    let sent = THREAD.with_borrow(|t| t.as_ref().is_some_and(|(_, ask)| ask.send(()).is_ok()));
    if sent && !matches!(status(), Status::Ready(_)) {
        STATUS.set(Status::Looking);
    }
}

/// From the Settings window: the app is to do it.
pub fn ask_install() {
    ask(TrayCommand::Update);
}

/// The same for starting again (a backup is put in place then).
pub fn ask_restart() {
    ask(TrayCommand::Restart);
}

fn ask(what: TrayCommand) {
    TO_APP.with_borrow(|t| {
        if let Some(tx) = t {
            tx.send(AppEvent::Run(what));
        }
    });
}

/// News from the thread. True: an update has just become ready.
pub fn note(now: Status) -> bool {
    let was = STATUS.replace(now.clone());
    matches!(now, Status::Ready(_) | Status::Newer(_)) && was != now
}

/// What to say after looking: a fetched update stays there without a network.
fn after(found: Option<Status>, ready: &Option<Offer>) -> Status {
    match (found, ready) {
        (Some(s @ Status::Ready(_)), _) => s,
        (_, Some(o)) => Status::Ready(o.clone()),
        (Some(s), None) => s,
        (None, None) => Status::Trouble,
    }
}

fn run(tx: &EventSender, asked: &Receiver<()>, by_itself: bool) {
    let mut ready: Option<Offer> = None;
    let mut wait = FIRST;
    loop {
        let next = if by_itself { asked.recv_timeout(wait) } else { asked.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        if next == Err(RecvTimeoutError::Disconnected) {
            return;
        }
        wait = EVERY;
        let found = look(&ready).inspect_err(|e| log::debug(&format!("update: {e}"))).ok();
        let now = after(found, &ready);
        if let Status::Ready(o) = &now {
            ready = Some(o.clone());
        }
        tx.send(AppEvent::Update(now));
    }
}

/// The build number in a tag (`build-34` -> 34).
fn build_number(tag: &str) -> Option<u32> {
    tag.rsplit(['-', '/', ' ']).find_map(|part| part.parse::<u32>().ok())
}

/// Whether `tag` names a newer CI build than `current`.
fn newer_build(tag: &str, current: &str) -> bool {
    match (build_number(tag), build_number(current)) {
        (Some(latest), Some(here)) => latest > here,
        _ => false,
    }
}

/// The release tag in either `version.json` or GitHub's release JSON.
fn tag_of(json: &serde_json::Value) -> Option<&str> {
    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("").trim();
    (!tag.is_empty()).then_some(tag)
}

/// Reads the latest tag from the static manifest first and only falls back
/// to GitHub's API when an older release has no manifest or it is unreachable.
fn latest_tag(net: &Net) -> Result<String, String> {
    match net.json(&format!("{FEED}{VERSION_FILE}")) {
        Ok(Some(json)) => {
            if let Some(tag) = tag_of(&json) {
                return Ok(tag.to_string());
            }
            log::debug("update: version.json has no tag; trying the GitHub API");
        }
        Ok(None) => log::debug("update: no version.json in the latest release; trying the GitHub API"),
        Err(e) => log::debug(&format!("update: static version.json unavailable ({e}); trying the GitHub API")),
    }
    let json = net.json(OWN_RELEASES).map_err(|e| e.to_string())?.ok_or("no release to be found")?;
    tag_of(&json).map(str::to_string).ok_or_else(|| "the release has no tag".into())
}

/// The patched fork has no auto-install: it only asks for the latest build
/// tag and lets the user know when there is something newer.
fn check_patched() -> Result<Status, String> {
    let net = Net::new().map_err(|e| e.to_string())?;
    let tag = latest_tag(&net)?;
    Ok(if newer_build(&tag, BUILD) { Status::Newer(tag) } else { Status::Latest })
}

fn run_manual(tx: &EventSender, asked: &Receiver<()>, by_itself: bool) {
    let mut wait = FIRST;
    loop {
        let next = if by_itself { asked.recv_timeout(wait) } else { asked.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        if next == Err(RecvTimeoutError::Disconnected) {
            return;
        }
        wait = MANUAL_EVERY;
        let now = check_patched().unwrap_or_else(|e| {
            log::debug(&format!("update check: {e}"));
            Status::Trouble
        });
        tx.send(AppEvent::Update(now));
    }
}

/// The setup that lies there, if it is still the one of `offer`.
fn fetched(offer: &Offer) -> Option<Vec<u8>> {
    std::fs::read(folder().join(SETUP)).ok().filter(|f| offer.matches(f))
}

/// Looks at the newest release, and fetches its setup if it is newer.
fn look(ready: &Option<Offer>) -> Result<Status, String> {
    let net = Net::new().map_err(|e| e.to_string())?;
    let json = net.json(&format!("{FEED}{OFFER}")).map_err(|e| e.to_string())?.ok_or("no release to be found")?;
    let offer = match offer::read(json, offer::current()) {
        Found::Latest => return Ok(Status::Latest),
        Found::Refused => return Err("the release isn't signed by the project".into()),
        Found::Newer(o) => o,
    };
    if ready.as_ref() == Some(&offer) && fetched(&offer).is_some() {
        return Ok(Status::Ready(offer));
    }
    let file = net.bytes(&format!("{FEED}{SETUP}")).map_err(|e| e.to_string())?.ok_or("the release has no setup")?;
    if !offer.matches(&file) {
        return Err("the setup isn't the one the release speaks of".into());
    }
    std::fs::create_dir_all(folder()).and_then(|_| std::fs::write(folder().join(SETUP), file)).map_err(|e| e.to_string())?;
    Ok(Status::Ready(offer))
}

/// Starts the fetched setup; it waits for this program to end, takes its
/// place and starts it again.
pub fn install() -> Result<(), String> {
    if PATCHED {
        return Err(tr("There is no update").into());
    }
    let Status::Ready(offer) = status() else { return Err(tr("There is no update").into()) };
    // Once more: it has been lying there.
    let Some(file) = fetched(&offer) else {
        check_now();
        return Err(tr("The update is being fetched again").into());
    };
    // Outside our folder, which it works on.
    let setup = std::env::temp_dir().join(SETUP);
    std::fs::write(&setup, file).map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("no folder")?;
    let from = folder().join("from.txt");
    let _ = std::fs::write(&from, env!("CARGO_PKG_VERSION"));
    install::start_setup(&setup, crate::setup::UPDATE, dir).inspect_err(|_| {
        // Nothing was tried, so the next start has nothing to report.
        let _ = std::fs::remove_file(&from);
    })
}

#[derive(Debug, PartialEq)]
pub enum Finished {
    /// This is the new version.
    New,
    /// The old one had to be started again.
    Not,
}

fn how_it_went(from: &str) -> Finished {
    if from.trim() == env!("CARGO_PKG_VERSION") { Finished::Not } else { Finished::New }
}

/// At the start: tidies up after an update; None: there was none.
pub fn finish() -> Option<Finished> {
    if STORE {
        return None;
    }
    if let Some(app) = data_dir().parent() {
        install::tidy(app);
    }
    let dir = folder();
    let from = std::fs::read_to_string(dir.join("from.txt")).ok()?;
    net::spawn("update-tidy", move || {
        // The setup that started us is about to end.
        for _ in 0..20 {
            let setup = std::env::temp_dir().join(SETUP);
            if (!setup.exists() || std::fs::remove_file(&setup).is_ok()) && std::fs::remove_dir_all(&dir).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        log::debug("update: its folder is still in use");
    });
    Some(how_it_went(&from))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer() -> Offer {
        let json = serde_json::from_str(offer::SIGNED).unwrap();
        let Found::Newer(o) = offer::read(json, [0, 0, 0]) else { panic!() };
        o
    }

    #[test]
    fn a_fetched_update_stays_without_a_network() {
        let o = offer();
        assert_eq!(after(None, &None), Status::Trouble);
        assert_eq!(after(None, &Some(o.clone())), Status::Ready(o.clone()));
        assert_eq!(after(Some(Status::Latest), &None), Status::Latest);
        assert_eq!(after(Some(Status::Ready(o.clone())), &None), Status::Ready(o));
    }

    #[test]
    fn the_same_version_again_means_it_didnt_work() {
        assert_eq!(how_it_went(concat!(env!("CARGO_PKG_VERSION"), "\r\n")), Finished::Not);
        assert_eq!(how_it_went("0.0.1"), Finished::New);
    }

    #[test]
    fn an_update_is_news_once() {
        let o = offer();
        assert!(!note(Status::Latest));
        assert!(note(Status::Newer("build-99".into())));
        assert!(!note(Status::Newer("build-99".into())));
        assert!(note(Status::Ready(o.clone())));
        assert!(!note(Status::Ready(o)));
    }

    #[test]
    fn build_tags_compare_by_number() {
        assert_eq!(build_number("build-34"), Some(34));
        assert_eq!(build_number("release"), None);
        assert!(newer_build("build-34", "build-33"));
        assert!(!newer_build("build-33", "build-33"));
        assert!(!newer_build("build-32", "build-33"));
        // A local build without a number never nags.
        assert!(!newer_build("build-34", ""));
    }

    #[test]
    fn reads_the_tag_from_static_or_api_json() {
        let static_manifest: serde_json::Value = serde_json::from_str(r#"{"tag_name":"build-64","assets":[]}"#).unwrap();
        let api_json: serde_json::Value = serde_json::from_str(r#"{"tag_name":"build-65"}"#).unwrap();
        assert_eq!(tag_of(&static_manifest), Some("build-64"));
        assert_eq!(tag_of(&api_json), Some("build-65"));
        assert_eq!(tag_of(&serde_json::json!({"tag_name": "  "})), None);
        assert_eq!(tag_of(&serde_json::json!({})), None);
    }

    #[test]
    fn a_patched_build_never_offers_or_installs_an_official_update() {
        assert!(PATCHED);
        assert_eq!(status(), Status::Patched);
        check_now();
        assert_eq!(status(), Status::Patched);
        assert!(install().is_err());
    }
}
