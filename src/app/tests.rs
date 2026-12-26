//! Tests for `src/app.rs`, kept in a child module so they see the same private items.

use super::*;

/// The whole app for real, opened, its tabs turned quickly, and closed:
/// what each step does to the memory. Nothing of the installed app's is
/// touched: the dock, the keys and the popups are off, and the data goes
/// beside the test. Run:
/// cargo test --release live_memory_of_the_tabs -- --ignored --nocapture
#[test]
#[ignore = "opens an island for a minute"]
fn live_memory_of_the_tabs() {
    use crate::render::device::tests::memory;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, SendMessageW};
    let wait = |ms: u64| {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < end {
            let mut m = MSG::default();
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&m) };
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    };
    let mut cfg = Config::default();
    cfg.taskbar.enabled = false;
    cfg.preview.enabled = false;
    cfg.general.updates = false;
    cfg.general.show_tray_icon = false;
    cfg.popups = crate::config::PopupsCfg {
        volume: false, mic: false, caps_lock: false, brightness: false, bluetooth: false, bluetooth_gone: false, notifications: false, wifi: false, duration_ms: 1500,
    };
    println!("at first: {}", memory());
    let _queue = crate::ui_thread().unwrap();
    let hwnd = overlay::create().unwrap();
    let (tx, rx) = EventSender::new(hwnd);
    overlay::attach(hwnd, Box::new(App::new(cfg, tx, rx, HANDLE::default()).unwrap()));
    let app = || unsafe { &mut *(windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA) as *mut App) };
    wait(3000);
    println!("started: {}", memory());
    let keep = || app().held_until = Some(u64::MAX);
    app().expand();
    keep();
    wait(1500);
    println!("opened: {}", memory());
    let n = app().panels.len();
    for i in 0..n {
        let id = app().panels[i].id();
        if app().size != SizeClass::Expanded {
            app().expand();
        }
        app().select_tab(id);
        let mut most = (0.0f32, 0);
        for at in 0..75 {
            wait(20);
            let mb = memory().split(' ').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            if mb > most.0 {
                most = (mb, at * 20);
            }
        }
        println!("{id:?}: {} (most {} MB after {} ms)", memory(), most.0, most.1);
    }
    let flush = || unsafe {
        let c = app().dev.d3d.GetImmediateContext().unwrap();
        c.ClearState();
        c.Flush();
        app().dev.rest();
    };
    let open = || {
        if app().size != SizeClass::Expanded {
            app().expand();
        }
    };
    flush();
    println!("flushed: {}", memory());
    for id in [PanelId::Notes, PanelId::Music, PanelId::Search, PanelId::Ai, PanelId::Calendar, PanelId::Widgets, PanelId::Wallpapers, PanelId::Tools, PanelId::Shelf, PanelId::TaskMgr, PanelId::ScreenTime, PanelId::Clipboard, PanelId::Notifications, PanelId::Controls] {
        for _ in 0..40 {
            open();
            app().select_tab(PanelId::Todo);
            wait(50);
            open();
            app().select_tab(id);
            wait(50);
        }
        wait(500);
        flush();
        println!("to {id:?} and back 40 times: {}", memory());
    }
    let turn = |by: i16| unsafe { SendMessageW(hwnd, WM_MOUSEHWHEEL, Some(WPARAM((by as u16 as usize) << 16)), Some(LPARAM(0))) };
    for round in 1..=4 {
        for k in 0..60 {
            // The pointer isn't there, so it closes now and then.
            if app().size != SizeClass::Expanded {
                app().expand();
            }
            turn(if (k / (n - 1)) % 2 == 0 { -120 } else { 120 });
            wait(60);
        }
        println!("turned {} times: {} (open {})", round * 60, memory(), app().size == SizeClass::Expanded);
        flush();
        println!("   flushed: {}", memory());
    }
    app().held_until = None;
    app().collapse();
    wait(1000);
    println!("closed: {}", memory());
    wait(17_000);
    println!("rested: {}", memory());
    unsafe { windows::Win32::UI::WindowsAndMessaging::DestroyWindow(hwnd).unwrap() };
}

#[test]
fn only_the_closed_island_catches_clicks_inside_the_larger_window() {
    let frame = RectI { left: -1240, top: 50, right: -680, bottom: 318 };
    let pill = RectI { left: -1060, top: 58, right: -860, bottom: 92 };
    let region = island_region(pill, frame);
    assert_eq!(region, RectI { left: 180, top: 8, right: 380, bottom: 42 });
    assert!(region.contains(180, 8) && region.contains(379, 41));
    assert!(!region.contains(179, 8) && !region.contains(380, 8));
    assert!(!region.contains(180, 7) && !region.contains(180, 42));
}

#[test]
fn fullscreen_clock_suppresses_popups_expansion_controls_and_volume_keys() {
    assert!(allows_island_action(false, Presence::Normal));
    assert!(allows_island_action(false, Presence::Slim));
    assert!(!allows_island_action(false, Presence::Hidden));
    assert!(!allows_island_action(false, Presence::FullscreenClock));
    assert!(!allows_island_action(true, Presence::Normal));
    assert_eq!(controls_action(allows_island_action(false, Presence::FullscreenClock)), ControlsAction::WindowsQuickSettings);
}

#[test]
fn a_fullscreen_hidden_island_still_follows_the_cursor() {
    // Shown: always polls; paused: never; hidden on one of two screens: polls to follow.
    assert!(polls(true, false, Presence::Normal, false, 1));
    assert!(polls(false, false, Presence::Hidden, true, 2));
    assert!(!polls(false, true, Presence::Hidden, true, 2));
    assert!(!polls(false, true, Presence::Normal, true, 2));
    assert!(!polls(false, false, Presence::Hidden, false, 2));
    assert!(!polls(false, false, Presence::Hidden, true, 1));
}

#[test]
fn a_composition_is_retyped_only_where_it_changed() {
    // Telex: "vie" then "viee" shows "viê", then "vieet" gives "viêt".
    assert_eq!(ime_steps("", "vie"), (0, "vie".into()));
    assert_eq!(ime_steps("vie", "viê"), (1, "ê".into()));
    assert_eq!(ime_steps("viê", "viêt"), (0, "t".into()));
    assert_eq!(ime_steps("viêt", "việt"), (2, "ệt".into()));
    assert_eq!(ime_steps("việt", ""), (4, String::new()));
    assert_eq!(ime_steps("abc", "abc"), (0, String::new()));
}

#[test]
fn the_unread_badge_is_a_small_pill_centred_on_its_line() {
    // #73: smaller than the old 11 pt dot's line, round for one digit.
    let one = strip_badge_rect(10.0, 17.0, 5.0);
    assert_eq!((one.w, one.h), (STRIP_BADGE_H, STRIP_BADGE_H));
    assert!((one.y + one.h / 2.0 - 17.0).abs() < 0.01);
    let two = strip_badge_rect(10.0, 17.0, 11.0);
    assert!(two.w > two.h, "\"9+\" is a pill");
    assert_eq!(two.x, 10.0);
}

#[test]
fn the_island_comes_to_the_front_when_it_opens_or_shows_a_popup() {
    // A top dock that slid out (or Windows' taskbar) may be in front of
    // it by now; Store review: it opened behind a taskbar on top.
    assert!(comes_to_front(SizeClass::Expanded, false));
    assert!(comes_to_front(SizeClass::Popup, false));
    assert!(comes_to_front(SizeClass::Level, false));
    assert!(!comes_to_front(SizeClass::Collapsed, false), "closed, it stays put");
    assert!(!comes_to_front(SizeClass::Idle, false));
    assert!(!comes_to_front(SizeClass::Expanded, true), "never over a game holding the screen (#37)");
}

#[test]
fn the_middle_of_the_music_island_shows_the_title_the_clock_or_nothing() {
    // #57: with the title off, the clock may fill the empty middle.
    assert_eq!(live_middle(SizeClass::Music, true), LiveMiddle::Title);
    assert_eq!(live_middle(SizeClass::Music, false), LiveMiddle::Title);
    assert_eq!(live_middle(SizeClass::Collapsed, true), LiveMiddle::Clock);
    assert_eq!(live_middle(SizeClass::Collapsed, false), LiveMiddle::Empty);
}

#[test]
fn the_clock_fits_between_the_cover_and_the_bars_of_the_closed_island() {
    let full = RectF { x: 0.0, y: 0.0, w: crate::config::IslandCfg::default().collapsed_w, h: 34.0 };
    let mid = live_title_area(full);
    let (k, _) = idle_fit_parts(mid.w, 40.0, 30.0, 20.0, 0.0, IDLE_PAD);
    assert!(k >= IDLE_MIN_SCALE, "the time stays readable");
}

#[test]
fn the_song_title_goes_between_the_cover_and_the_bars() {
    let full = RectF { x: 12.0, y: 0.0, w: 326.0, h: 34.0 };
    let t = live_title_area(full);
    assert!(t.x >= full.x + LIVE_PAD + LIVE_ART, "after the cover");
    assert!(t.x + t.w <= full.x + full.w - LIVE_PAD - LIVE_BARS_W, "before the bars");
    assert!(t.w > 200.0, "room for a title");
}

#[test]
fn closed_music_subtitle_prefers_lyric_and_falls_back_to_artist() {
    let mut live = crate::panels::Live {
        art: None,
        color: crate::config::Rgba(0xFF, 0xFF, 0xFF, 0xFF),
        playing: true,
        title: "Song".into(),
        artist: "Artist".into(),
        lyric: Some("Current lyric line".into()),
        next_lyric_ms: Some(2_400),
        has_lyrics: true,
    };
    assert_eq!(live_subtitle(&live), "Current lyric line");
    live.lyric = Some(String::new());
    assert_eq!(live_subtitle(&live), "Artist");
    live.lyric = None;
    assert_eq!(live_subtitle(&live), "Artist");
}

#[test]
fn closed_lyric_timer_only_arms_while_closed_visible_and_playing() {
    let live = crate::panels::Live {
        art: None,
        color: crate::config::Rgba(0xFF, 0xFF, 0xFF, 0xFF),
        playing: true,
        title: "Song".into(),
        artist: "Artist".into(),
        lyric: Some("Line".into()),
        next_lyric_ms: Some(1_800),
        has_lyrics: true,
    };
    assert_eq!(closed_lyric_delay(SizeClass::Music, false, Presence::Normal, Some(&live)), Some(1_800));
    assert_eq!(closed_lyric_delay(SizeClass::Expanded, false, Presence::Normal, Some(&live)), None);
    assert_eq!(closed_lyric_delay(SizeClass::Collapsed, false, Presence::Normal, Some(&live)), None);
    assert_eq!(closed_lyric_delay(SizeClass::Slim, false, Presence::Slim, Some(&live)), None);
    assert_eq!(closed_lyric_delay(SizeClass::Music, true, Presence::Normal, Some(&live)), None);
    assert_eq!(closed_lyric_delay(SizeClass::Music, false, Presence::Hidden, Some(&live)), None);
    let paused = crate::panels::Live { playing: false, ..live };
    assert_eq!(closed_lyric_delay(SizeClass::Music, false, Presence::Normal, Some(&paused)), None);
}

#[test]
fn a_long_clock_shrinks_to_fit_then_lets_the_day_go() {
    // Fits: as it is (time, date, weekday, notification mark).
    assert_eq!(idle_fit_parts(150.0, 45.0, 35.0, 20.0, 14.0, IDLE_PAD), (1.0, true));
    // A little too long (Spanish "06:43 p. m. va. 12 dic.", #47): smaller.
    let (k, day) = idle_fit_parts(150.0, 55.0, 45.0, 26.0, 14.0, IDLE_PAD);
    assert!(day && k < 1.0 && k >= IDLE_MIN_SCALE);
    let gap = (150.0 - (55.0 + 45.0 + 26.0 + 14.0) * k) / 4.0;
    assert!(gap >= IDLE_PAD - 0.01, "all four gaps keep at least IDLE_PAD: {gap}");
    // Far too long: the day goes, the time and dot stay whole.
    assert_eq!(idle_fit_parts(150.0, 70.0, 140.0, 30.0, 14.0, IDLE_PAD), (1.0, false));
}

#[test]
fn the_date_sits_left_the_weekday_between_and_the_time_right_with_even_gaps() {
    let (date_x, week_x, time_x) = idle_places(148.0, 30.0, 42.0, 24.0, 0.0);
    let gaps = [date_x, week_x - (date_x + 42.0), time_x - (week_x + 24.0), 148.0 - (time_x + 30.0)];
    assert!(gaps.iter().all(|g| (*g - 13.0).abs() < 0.01), "{gaps:?}");
    assert!(date_x > IDLE_PAD, "the date keeps clear of the rounded end");
    assert!(week_x > date_x + 42.0 && time_x > week_x + 24.0, "date, weekday, time in that order");
}

#[test]
fn a_running_timer_takes_the_date_place_with_three_even_gaps() {
    let (timer_x, _, time_x) = idle_places(148.0, 30.0, 35.0, 0.0, 0.0);
    let left = timer_x;
    let middle = time_x - (timer_x + 35.0);
    let right = 148.0 - (time_x + 30.0);
    assert!((left - middle).abs() < 0.01 && (middle - right).abs() < 0.01, "{left} {middle} {right}");
}

#[test]
fn a_notification_mark_keeps_the_time_off_the_right_edge() {
    let (date_x, _, time_x) = idle_places(148.0, 30.0, 42.0, 24.0, 14.0);
    assert!((date_x - 9.5).abs() < 0.01, "left gap {date_x}");
    assert!((time_x + 30.0 + 14.0 - (148.0 - date_x)).abs() < 0.01, "mark ends at the right gap");
    // Scaled clock (#62) uses scaled gap and padding, and still drops a very long day.
    assert_eq!(idle_fit_scaled(222.0, 75.0, 60.0, 0.0, IDLE_GAP * 1.5, IDLE_PAD * 1.5), (1.0, true));
    assert_eq!(idle_fit_scaled(222.0, 90.0, 180.0, 14.0, IDLE_GAP * 1.5, IDLE_PAD * 1.5), (1.0, false));
    // Only the time is wanted: no room is kept for a day.
    assert_eq!(idle_fit(150.0, 70.0, 0.0, 14.0), (1.0, false));
}
use crate::config::Rgba;

#[test]
fn the_tray_icon_can_be_hidden_with_or_without_the_dock() {
    let mut cfg = Config::default();
    cfg.general.show_tray_icon = false;
    // A right-click on the island has its menu (#22).
    assert!(!tray_visible(&cfg));
    cfg.general.show_tray_icon = true;
    assert!(tray_visible(&cfg));
}

#[test]
fn the_thin_line_takes_the_music_colour_only_when_asked() {
    let song = Rgba(0xE0, 0xE0, 0xE0, 0xFF);
    assert_eq!(slim_glow(Some(song), true), Some(Rgba(0xE0, 0xE0, 0xE0, 0xCC)));
    assert_eq!(slim_glow(Some(song), false), None, "off: the line keeps the island's own colour");
    assert_eq!(slim_glow(None, true), None, "nothing playing");
}

fn notice(aumid: &str) -> PopupKind {
    PopupKind::Notification { app: "App".into(), title: "Hi".into(), body: String::new(), aumid: aumid.into() }
}

#[test]
fn a_notification_showing_opens_the_island_on_its_tab() {
    let ids = [PanelId::Music, PanelId::Notifications];
    assert_eq!(tab_on_open(Some(&notice("a.b")), &ids, 0), 1);
    assert_eq!(tab_on_open(Some(&PopupKind::Error("x".into())), &ids, 0), 0, "other popups keep the tab");
    assert_eq!(tab_on_open(None, &ids, 0), 0);
    assert_eq!(tab_on_open(Some(&notice("a.b")), &[PanelId::Music], 0), 0, "no tab to show it in");
}

#[test]
fn a_click_on_a_notification_opens_the_app_it_came_from() {
    assert_eq!(app_of_popup(Some(&notice("com.squirrel.Discord.Discord"))), Some(("com.squirrel.Discord.Discord", "App")));
    assert_eq!(app_of_popup(Some(&notice(""))), None, "nothing known to open");
    assert_eq!(app_of_popup(Some(&PopupKind::Error("x".into()))), None);
    assert_eq!(app_of_popup(None), None);
}

#[test]
fn windows_quick_settings_on_the_battery_takes_the_controls_tab_off_the_island() {
    use crate::config::BatteryOpens;
    let mut cfg = Config::default();
    assert!(panel_ids(&cfg).contains(&PanelId::Controls));
    cfg.taskbar.battery = BatteryOpens::Windows;
    // With the dock off, the battery button isn't there: the tab stays.
    assert!(panel_ids(&cfg).contains(&PanelId::Controls));
    cfg.taskbar.enabled = true;
    let ids = panel_ids(&cfg);
    assert!(!ids.contains(&PanelId::Controls));
    assert_eq!(ids.len(), panel_ids(&Config::default()).len() - 1);
}

#[test]
fn a_solid_closed_island_hides_what_is_behind_but_the_open_one_stays_glass() {
    use crate::config::{Backdrop, Rgba, Theme};
    for size in [SizeClass::Slim, SizeClass::Idle, SizeClass::Collapsed] {
        assert!(solid_closed(true, size));
        assert!(!solid_closed(false, size));
    }
    assert!(!solid_closed(true, SizeClass::Expanded));
    let glass = Theme { tint: Rgba(0x20, 0x30, 0x40, 0x80), ..Theme::default() };
    let s = solid_of(glass.clone());
    assert_eq!((s.backdrop, s.tint), (Backdrop::Solid, Rgba(0x20, 0x30, 0x40, 0xFF)));
    assert_eq!(s.text, glass.text);
}

#[test]
fn the_music_colour_is_on_the_closed_island_only() {
    let c = Some(Rgba(250, 250, 250, 255));
    for size in [SizeClass::Slim, SizeClass::Idle, SizeClass::Collapsed, SizeClass::Level, SizeClass::Popup] {
        assert_eq!(music_colour(c, true, size), c, "{size:?}");
    }
    assert_eq!(music_colour(c, true, SizeClass::Expanded), None, "open, the text must stay easy to read");
    assert_eq!(music_colour(c, false, SizeClass::Collapsed), None, "not chosen");
    assert_eq!(music_colour(None, true, SizeClass::Collapsed), None);
}

#[test]
fn notch_opened_from_the_dock_waits_for_the_pointer() {
    assert!(held_open(Some(6_000), 1_000));
    assert!(!held_open(Some(6_000), 6_000));
    assert!(!held_open(None, 1_000));
}

#[test]
fn the_closed_island_catches_the_pointer_only_on_its_own_rect() {
    for size in [SizeClass::Slim, SizeClass::Idle, SizeClass::Collapsed, SizeClass::Music] {
        assert_eq!(App::closed_click_through(size, true), Some(false), "{size:?}");
        assert_eq!(App::closed_click_through(size, false), Some(true), "{size:?}");
    }
    assert_eq!(App::closed_click_through(SizeClass::Expanded, false), None);
    assert_eq!(App::closed_click_through(SizeClass::Level, true), None);
    assert_eq!(App::closed_click_through(SizeClass::Popup, true), None);
}

#[test]
fn the_calendar_stands_in_for_silent_music_only() {
    let (m, c) = (Some(0), Some(1));
    assert_eq!(first_tab(0, m, c, false, false), (1, true));
    assert_eq!(first_tab(1, m, c, true, true), (0, false));
    // Picked by hand, it stays; other tabs always do.
    assert_eq!(first_tab(1, m, c, true, false), (1, false));
    assert_eq!(first_tab(4, m, c, false, false), (4, false));
    assert_eq!(first_tab(0, m, None, false, false), (0, false));
}

#[test]
fn battery_opens_the_notch_tab_or_windows_quick_settings() {
    assert_eq!(controls_action(true), ControlsAction::Notch);
    assert_eq!(controls_action(false), ControlsAction::WindowsQuickSettings);
}

#[test]
fn characters_that_come_in_two_are_put_together() {
    let mut half = None;
    assert_eq!(joined(&mut half, u16::from(b'a')), Some('a'));
    assert_eq!(joined(&mut half, 0xD83D), None);
    assert_eq!(joined(&mut half, 0xDC4D), Some('👍'));
    assert_eq!(joined(&mut half, 0xD83D), None);
    assert_eq!(joined(&mut half, u16::from(b'b')), Some('b'));
    assert_eq!(joined(&mut half, 0xDC4D), None);
}

#[test]
fn slim_line_redraws_when_the_music_colour_changes() {
    let (a, b) = (Some(Rgba(1, 2, 3, 255)), Some(Rgba(9, 9, 9, 255)));
    assert!(needs_redraw(SizeClass::Slim, true, a, b));
    assert!(needs_redraw(SizeClass::Slim, true, None, a));
    assert!(!needs_redraw(SizeClass::Slim, true, a, a));
    assert!(needs_redraw(SizeClass::Collapsed, true, a, a));
    assert!(!needs_redraw(SizeClass::Expanded, false, a, b));
}

#[test]
#[ignore = "a picture for the README"]
fn picture_closed() {
    let theme = crate::config::Theme::default();
    crate::ui::painter::shot::clear("closed", 160, 30, |p| draw_idle(p, RectF { x: 0.0, y: 0.0, w: 160.0, h: 30.0 }, &theme, ClockDate::Day, None, None, 1.0));
}
