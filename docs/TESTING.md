# Manual smoke checklist

Automated coverage runs in `.github/workflows/ci.yml` and `.github/workflows/build.yml`:
`cargo clippy --all-targets --locked -- -D warnings` plus `cargo test --release --locked`.
The pre-existing 1.4.0 Clippy lints (Rust 1.101) are listed as crate-level
`allow`s at the top of `src/main.rs`; any other warning fails the gate.
The items below are the things unit tests cannot prove on their own (kept in
sync with `CLAUDE.md` → “Not proven yet”). Tick them on real hardware before
announcing a release.

## Release and update paths

- [ ] **Patched update check (static manifest):** install the latest build,
  confirm `docs/version.json` is reachable on GitHub Pages and has the expected
  `build-N` tag. In Settings → Updates, check now: with a newer `version.json`
  the app shows the newer build; with the same tag it reports up to date.
- [ ] **Patched update check (API fallback):** temporarily block or rename
  `version.json` (or test an older release without it, such as `build-49`).
  The check still succeeds through `api.github.com/repos/huuohuo/lumenperch/releases/latest`.
  Also confirm a 404/rate-limit on the API surfaces “trouble”, never a crash.
- [ ] **Download page:** open <https://huuohuo.github.io/lumenperch/> with a
  clean cache. It shows the version and asset sizes from `version.json`; block
  `version.json` and confirm it falls back to the GitHub API.
- [ ] **Release workflow:** run `Build LumenPerch` via `workflow_dispatch` on a
  branch with `publish=false`: it completes Clippy/Test/Package and uploads an
  artifact without creating a release. Only `main` + `publish=true` publishes
  `build-<run>`, attaches `version.json`, and pushes `docs/version.json`.
- [ ] **CI gate:** open a pull request and confirm `CI / check` runs Clippy and
  tests; a deliberate warning fails Clippy.
- [ ] **Local `release.ps1 -Publish`:** fails immediately with the redirect
  message and creates no tag or release.

## Settings: date on the island clock (scheme C)

- [ ] **Wide window (default size):** the row is its own card; title and
  description on the left; “Show date” switch top-right; four format cards
  (Weekday / Day and month / Windows / Full date) beneath, each showing today’s
  date in that format. Selected card uses the theme accent; the others stay
  neutral. No text overlaps or truncates at 100% and 150% scale.
- [ ] **Narrow window (minimum size):** cards stack below the description and
  stay inside the card; the switch stays reachable; no hit region leaves the
  window (the automated `clock_date_offers_a_switch_and_four_format_cards`
  test covers bounds, but check the visual result).
- [ ] **Switch behaviour:** turning “Show date” off writes `clock_date = "none"`
  and the island clock hides the date. Turning it on restores the last chosen
  format (or Day after a fresh start with “none”). Clicking a card while the
  switch is off selects that format and turns the date back on.
- [ ] **Persistence:** restart the app and Settings; the selected format
  persists in `config.toml` under `[island] clock_date`.
- [ ] **All 12 languages:** switch language and check long translations
  (German, Hindi, Vietnamese, Russian) fit the 78 px cards or truncate cleanly
  without pushing cards out of the window.

## Still not proven on real hardware

- [ ] Store copy updates through the Microsoft Store (Partner Center upload,
  Store-signed package, relaunch after update).
- [ ] Mixed-DPI dual screens: island position, dock per screen, work-area
  reservation, tray placement and the “other screen” follow mode.
- [ ] Windows 10 copy: tray icons, dock hiding/restoring Explorer, Win+D,
  notification identity, and the Store build on Windows 10.
- [ ] ARM64 real hardware: first start, setup/install, notifications, dock,
  updater path (build and link only so far).
- [ ] Converting a document while the user’s own Office instance is open
  (hidden Office process, macros off, user window untouched).
- [ ] Administrator-elevated programs whose icons identify them only by GUID.
- [ ] SpotiFast volume slider (#236), voice tools on Ctrl+Win (#248), players
  without a length (#247), muting two microphones at once (#202).
- [ ] Portable copy “Set up” (#253) end to end from a clean Windows account.
- [ ] #304 click-past-Start fullscreen recovery with a real game.
- [ ] Microsoft Store package build (`cargo --features store`, `scripts\store.ps1`)
  still runs the Clippy gate: `cargo clippy --all-targets --locked --features store -- -D warnings`.