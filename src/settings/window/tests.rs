//! Tests for `src/settings/window.rs`, kept in a child module so they see the same private items.

use super::*;

/// The window at its first size, less the title bar.
const W: f32 = START_W;
const H: f32 = START_H - 32.0;

fn view(title: &str, ptr: Pointer) -> View {
    let pages = pages();
    let page = pages.iter().position(|p| p.title == title).expect("page");
    let clock_seed = ClockDate::Day;
    let mut v = View { pages, page, cfg: Config::default(), scroll: 0.0, scroll_to: 0.0, glide: None, drag: None, provider: 0, apps_said: None, unsaved: None, clock_date_last: clock_seed, ptr, size: (W, H), flip: None, support: false };
    v.clamp_scroll();
    v
}

fn drawn(name: &str, v: &View) -> Vec<(RectF, Hit)> {
    let mut hits = Vec::new();
    crate::ui::painter::shot::take(name, W as u32, H as u32, |p| v.draw(p, true, &mut hits));
    hits
}

#[test]
fn support_sits_at_the_sidebar_foot_only_when_it_fits_under_the_pages() {
    let n = pages().len();
    let r = support_spot(H, n).expect("room at the first size");
    assert!(r.y >= NAV_TOP + n as f32 * NAV_STEP, "under the last page");
    assert!(r.y + r.h <= H, "inside the window");
    assert_eq!(support_spot(NAV_TOP + n as f32 * NAV_STEP, n), None, "no room, no link");
}

#[test]
fn wechat_support_card_fits_and_sits_above_the_page() {
    let mut v = view("Data & about", Pointer::default());
    v.support = true;
    let hits = drawn("settings-support-qr", &v);
    let modal = SupportModal::at((W, H));
    assert!(modal.card.x >= 0.0 && modal.card.x + modal.card.w <= W, "{:?}", modal.card);
    assert!(modal.card.y >= 0.0 && modal.card.y + modal.card.h <= H, "{:?}", modal.card);
    assert!(modal.poster.w >= 320.0, "large enough to scan: {:?}", modal.poster);
    assert!((modal.poster.w / modal.poster.h - 1377.0 / 1876.0).abs() < 0.01);
    assert!(modal.close.x >= modal.card.x && modal.close.x + modal.close.w <= modal.card.x + modal.card.w);
    assert!(hits.iter().any(|(_, h)| matches!(h, Hit::SupportCard)));
    assert!(hits.iter().any(|(_, h)| matches!(h, Hit::SupportClose)));
    assert!(matches!(hits.last().map(|(_, h)| h), Some(Hit::SupportClose)), "the × is hit first");
    let small = SupportModal::at((MIN_W, MIN_H - 32.0));
    assert!(small.card.y >= 0.0 && small.card.y + small.card.h <= MIN_H - 32.0, "{:?}", small.card);
}

#[test]
fn every_page_draws_inside_the_window() {
    for page in pages() {
        let hits = drawn("settings-any", &view(page.title, Pointer::default()));
        assert!(hits.iter().any(|(_, h)| !matches!(h, Hit::Nav(_))), "{}", page.title);
        for (r, h) in &hits {
            assert!(r.x >= 0.0 && r.x + r.w <= W && r.y + r.h > 0.0, "{}: {h:?} at {r:?}", page.title);
        }
    }
}

#[test]
fn a_change_that_was_not_saved_says_why() {
    assert!(why_unsaved(&SaveError::Disk("denied".into())).contains("folder"));
    assert!(why_unsaved(&SaveError::Refused("bad".into())).contains("config.toml"));
    let mut v = view("General", Pointer::default());
    v.unsaved = Some("Not saved. LumenPerch can't write to its folder: C:\\Program Files\\LumenPerch\\data".into());
    crate::ui::painter::shot::take("settings-unsaved", 900, 300, |p| v.draw(p, true, &mut Vec::new()));
}

#[test]
fn a_flipped_switch_slides_from_its_old_side() {
    let mut v = view("General", Pointer::default());
    v.flip = Some(("general", "start_with_windows", true, Instant::now()));
    assert!(v.slid("general", "start_with_windows", true) < 0.2, "just flipped: still near off");
    assert_eq!(v.slid("general", "other", true), 1.0, "other switches stay put");
    assert_eq!(v.slid("general", "start_with_windows", false), 0.0, "the change did not take: no slide");
    v.flip = Some(("general", "start_with_windows", false, Instant::now() - Duration::from_secs(1)));
    assert_eq!(v.slid("general", "start_with_windows", false), 0.0, "settled off");
}

#[test]
fn a_switch_flips_from_anywhere_on_its_row() {
    let hits = drawn("settings-general", &view("General", Pointer::default()));
    let (r, _) = hits.iter().find(|(_, h)| matches!(h, Hit::Toggle("general", "start_with_windows", _))).expect("switch row");
    assert!(r.w > W - SIDEBAR_W - 2.0 * PAD - 1.0 && r.h >= ROW_H, "{r:?}");
}

#[test]
fn clock_date_offers_a_switch_and_four_format_cards() {
    let mut v = view("General", Pointer::default());
    let i = v.pages[v.page].rows.iter().position(|r| matches!(r.control, Control::ClockDate)).expect("clock date row");
    let (heights, groups) = (v.row_heights(), cards(&v.pages[v.page].rows));
    let (ys, _) = stack(&heights, &groups);
    v.scroll = (TOP + ys[i] - 160.0).max(0.0);
    v.clamp_scroll();
    let hits = drawn("settings-clock-date", &v);
    assert!(hits.iter().any(|(_, h)| matches!(h, Hit::ClockDateToggle(false))), "default Day is on; the switch turns it off");
    let cards_hit: Vec<_> = hits.iter().filter(|(_, h)| matches!(h, Hit::Choice("island", "clock_date", _))).collect();
    assert_eq!(cards_hit.len(), 4);
    let values: Vec<_> = cards_hit
        .iter()
        .filter_map(|(_, h)| if let Hit::Choice(_, _, value) = h { Some(*value) } else { None })
        .collect();
    assert_eq!(values, ["weekday", "day", "short", "iso"]);
    for (r, _) in cards_hit {
        assert!(r.x >= 0.0 && r.x + r.w <= W && r.y >= TOP && r.y + r.h <= H, "card inside the visible window: {r:?}");
    }
    // Narrow windows stack the cards under the label without leaving the card.
    let mut narrow = view("General", Pointer::default());
    narrow.size = (MIN_W, MIN_H - 32.0);
    let row_w = narrow.content_w();
    assert!(!clock_date_wide(row_w));
    assert_eq!(clock_date_height(row_w), CLOCK_STACK_H);
    assert!(clock_date_wide(W - SIDEBAR_W - 2.0 * PAD), "the first size sits beside the label");
}

#[test]
fn clock_date_switch_remembers_the_last_format() {
    assert_eq!(toggled_clock_date(ClockDate::Iso, ClockDate::Day, false), (ClockDate::None, ClockDate::Iso));
    assert_eq!(toggled_clock_date(ClockDate::None, ClockDate::Iso, true), (ClockDate::Iso, ClockDate::Iso));
    assert_eq!(toggled_clock_date(ClockDate::None, ClockDate::None, true), (ClockDate::Day, ClockDate::Day));
    for d in [ClockDate::None, ClockDate::Weekday, ClockDate::Day, ClockDate::Short, ClockDate::Iso] {
        assert_eq!(clock_date_of(clock_date_key(d)), Some(d));
    }
}

/// Run with NP_SHOTS set to look at them.
/// Long and non-Latin text in the Settings window. Run alone with NP_SHOTS
/// set: it changes the app's language while it draws.
#[test]
#[ignore]
fn picture_settings_languages() {
    use crate::i18n::{Lang, set};
    for (lang, name) in [(Lang::Ja, "ja"), (Lang::Hi, "hi"), (Lang::De, "de"), (Lang::Ru, "ru"), (Lang::ZhCn, "zh"), (Lang::Ko, "ko"), (Lang::Es, "es"), (Lang::He, "he")] {
        set(lang);
        drawn(&format!("settings-taskbar-{name}"), &view("Taskbar", Pointer::default()));
    }
    set(Lang::En);
}

#[test]
#[ignore = "pictures to look at"]
fn picture_settings_about() {
    drawn("settings-about", &view("Data & about", Pointer::default()));
    backup::pretend_chosen(&std::env::temp_dir().join("no-such-folder"));
    crate::i18n::set(crate::i18n::Lang::De);
    let mut narrow = view("Data & about", Pointer::default());
    narrow.size = (MIN_W, MIN_H - 32.0);
    crate::ui::painter::shot::take("settings-backup-narrow", MIN_W as u32, (MIN_H - 32.0) as u32, |p| narrow.draw(p, true, &mut Vec::new()));
    crate::i18n::set(crate::i18n::Lang::En);
    backup::forget();
}

#[test]
#[ignore = "pictures to look at"]
fn picture_settings_ai() {
    let mut v = view("AI", Pointer::default());
    v.cfg.ai.hidden = vec!["poe".into(), "kimi".into()];
    v.cfg.ai.apps = vec![
        config::AiApp { name: "Claude".into(), target: r"shell:AppsFolder\Claude_pzs8sxrjxfjjc!Claude".into() },
        config::AiApp { name: "Phind".into(), target: "https://www.phind.com/".into() },
    ];
    v.apps_said = Some("The clipboard has no link or program path.");
    drawn("settings-ai", &v);
    v.scroll = f32::MAX;
    v.clamp_scroll();
    drawn("settings-ai-end", &v);
    let mut m = view("Music", Pointer::default());
    m.cfg.music.player = "Spotify.exe".into();
    drawn("settings-music", &m);
}

#[test]
#[ignore = "pictures to look at"]
fn picture_settings() {
    let at = |x: f32, y: f32| Pointer { at: Some((x, y)), down: false };
    drawn("settings-general", &view("General", at(600.0, 140.0)));
    let mut language = view("General", at(560.0, 560.0));
    language.scroll = f32::MAX;
    language.clamp_scroll();
    drawn("settings-language", &language);
    drawn("settings-appearance", &view("Appearance", at(120.0, 98.0)));
    drawn("settings-taskbar", &view("Taskbar", Pointer { at: Some((697.0, 282.0)), down: true }));
    drawn("settings-tabs", &view("Tabs", at(780.0, 190.0)));
    drawn("settings-data", &view("Data & about", at(330.0, 205.0)));
    drawn("settings-calendar", &view("Calendar", Pointer::default()));
    let mut narrow = view("Taskbar", at(330.0, 210.0));
    narrow.size = (MIN_W, MIN_H - 32.0);
    let mut hits = Vec::new();
    crate::ui::painter::shot::take("settings-narrow", MIN_W as u32, (MIN_H - 32.0) as u32, |p| narrow.draw(p, true, &mut hits));
}

#[test]
fn buttons_that_dont_fit_go_on_the_next_line() {
    let labels = ["Check for updates", "Project page", "Releases", "Support LumenPerch"];
    assert_eq!(button_rows(&labels, 900.0), [0, 0, 0, 0]);
    assert_eq!(button_rows(&labels, 460.0), [0, 0, 0, 1]);
    assert_eq!(button_rows(&labels, 10.0), [0, 1, 2, 3], "one a line at worst, never an empty line");
}

#[test]
fn rows_of_a_card_touch_and_cards_stand_apart() {
    let (ys, total) = stack(&[50.0, 64.0, 50.0, 120.0], &[0..2, 2..3, 3..4]);
    assert_eq!(ys, [0.0, 50.0, 114.0 + CARD_GAP, 164.0 + 2.0 * CARD_GAP]);
    assert_eq!(total, 284.0 + 2.0 * CARD_GAP);
    assert_eq!(stack(&[], &[]), (vec![], 0.0));
}

#[test]
fn the_pointer_is_over_the_topmost_thing() {
    let a = RectF { x: 0.0, y: 0.0, w: 100.0, h: 40.0 };
    let b = RectF { x: 60.0, y: 10.0, w: 20.0, h: 20.0 };
    let hits = [(a, Hit::Nav(0)), (b, Hit::OpenData)];
    assert_eq!(under(&hits, Some((70.0, 20.0))), Some(b));
    assert_eq!(under(&hits, Some((10.0, 20.0))), Some(a));
    assert_eq!(under(&hits, Some((10.0, 50.0))), None);
    assert_eq!(under(&hits, None), None);
}

#[test]
fn a_wheel_step_glides_from_where_the_page_is_to_where_it_is_going() {
    let now = Instant::now();
    let g = ScrollGlide::new(0.0, 60.0, now);
    assert_eq!(g.at(now), (0.0, false), "the step starts where the page was");
    let (early, done) = g.at(now + Duration::from_millis(45));
    let (late, done_late) = g.at(now + Duration::from_millis(105));
    assert!(early > 0.0 && early < late && late < 60.0 && !done && !done_late, "{early} {late}");
    assert!(60.0 - late < 60.0 - early, "eases out: slower near the end");
    assert_eq!(g.at(now + Duration::from_millis(200)), (60.0, true));
    assert_eq!(g.at(now + Duration::from_secs(2)), (60.0, true));
}

#[test]
fn the_scroll_and_where_the_wheel_is_taking_it_stay_on_the_page() {
    let mut v = view("General", Pointer::default());
    let max = v.max_scroll();
    assert!(max > 0.0, "the General page scrolls at this size");
    v.scroll = f32::MAX;
    v.scroll_to = f32::MAX;
    v.glide = Some(ScrollGlide::new(0.0, f32::MAX, Instant::now()));
    v.clamp_scroll();
    assert_eq!((v.scroll, v.scroll_to, v.glide.map(|g| g.to)), (max, max, Some(max)));
    v.scroll = -20.0;
    v.scroll_to = -20.0;
    v.clamp_scroll();
    assert_eq!((v.scroll, v.scroll_to), (0.0, 0.0));
}

#[test]
fn a_dragged_slider_redraws_only_when_its_value_changes() {
    assert!(!slider_moved(10.0, 10.0, 1.0));
    assert!(!slider_moved(10.0, 10.006, 1.0), "sub-step moves still show 10");
    assert!(slider_moved(10.0, 11.0, 1.0));
    assert!(slider_moved(40.0, 45.0, 5.0));
}
