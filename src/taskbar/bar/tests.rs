//! Tests for `src/taskbar/bar.rs`, kept in a child module so they see the same private items.

#[test]
fn a_dock_comes_in_front_after_it_moved_and_its_strip_always() {
    assert!(comes_forward(Place::Out, true) && !comes_forward(Place::Out, false));
    assert!(comes_forward(Place::Tucked, true) && comes_forward(Place::Tucked, false));
    // Nothing is shown over a fullscreen app.
    assert!(!comes_forward(Place::Gone, true));
}

/// Why the dock keeps its place in front when it moves (#194): a window
/// put behind the first of two topmost ones becomes topmost itself.
/// cargo test live_a_window_put_between -- --ignored --nocapture
#[test]
#[ignore]
fn live_a_window_put_between_topmost_ones_stays_on_top() {
    use windows::Win32::UI::WindowsAndMessaging::{GWL_EXSTYLE, GetWindowLongW, WINDOW_EX_STYLE, WS_EX_NOACTIVATE};
    let make = |ex: WINDOW_EX_STYLE| unsafe { CreateWindowExW(ex | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("Static"), w!(""), WS_POPUP, 0, 0, 1, 1, None, None, None, None).unwrap() };
    let topmost = |h: HWND| unsafe { GetWindowLongW(h, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0;
    let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    let (dock, other, app) = (make(WS_EX_TOPMOST), make(WS_EX_TOPMOST), make(WINDOW_EX_STYLE(0)));
    unsafe {
        let first = |h: HWND| SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, keep).unwrap();
        first(dock);
        first(other);
        println!("at first topmost: {}", topmost(app));
        // The dock jumps in front just before the window is put behind it.
        first(dock);
        SetWindowPos(app, Some(dock), 0, 0, 0, 0, keep).unwrap();
        println!("behind the dock, with another below: topmost {}", topmost(app));
        for h in [dock, other, app] {
            DestroyWindow(h).unwrap();
        }
    }
}

use super::*;

const MIC_TEST_ACCENT: Rgba = Rgba(1, 2, 3, 0xFF);

#[test]
fn the_network_button_shows_its_signal() {
    let t = Theme::default();
    assert_eq!(net_look(Net::Wifi(Some(4)), &t).0, GLYPH_WIFI);
    assert_eq!(net_look(Net::Wifi(None), &t).0, GLYPH_WIFI);
    assert_eq!(net_look(Net::Wifi(Some(1)), &t).0, GLYPH_WIFI_1);
    assert_eq!(net_look(Net::Wifi(Some(3)), &t).0, GLYPH_WIFI_3);
    assert_eq!(net_look(Net::Wired, &t), (GLYPH_WIRED, t.text));
    assert_eq!(net_look(Net::Offline, &t), (GLYPH_WIFI, t.subtext));
}

#[test]
fn a_full_width_dock_lies_flat_on_the_edge_with_square_corners() {
    assert_eq!(flat(true, 8.0), (0.0, 0.0), "like Windows' own taskbar (#37)");
    assert_eq!(flat(false, 8.0), (8.0, DOCK_RADIUS));
}

#[test]
fn the_speaker_shows_the_level_in_waves_and_a_cross_when_muted() {
    let at = |level, muted| Sound::of(level, muted).glyph();
    assert_eq!(at(0.5, true), GLYPH_SOUND_MUTED);
    assert_eq!(at(0.0, false), GLYPH_SOUND[0]);
    assert_eq!(at(0.2, false), GLYPH_SOUND[1]);
    assert_eq!(at(0.5, false), GLYPH_SOUND[2]);
    assert_eq!(at(1.0, false), GLYPH_SOUND[3]);
    // A level the glyph can't show doesn't count as a change.
    assert_eq!(Sound::of(0.50, false), Sound::of(0.52, false));
    assert_ne!(Sound::of(0.50, false), Sound::of(0.50, true));
}

#[test]
fn tray_highlights_follow_the_dock_height_on_each_edge() {
    for side in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
        for (across, expected) in [(30.0, 30.0), (40.0, 34.0), (48.0, 40.0), (76.0, 68.0)] {
            for along in [26.0, TRAY_W, 48.0, 74.0] {
                let (w, h) = if side.is_vertical() { (across, along) } else { (along, across) };
                let cell = RectF { x: 31.5, y: 12.0, w, h };
                let hl = tray_highlight(cell, side);
                let (len, thickness) = if side.is_vertical() { (hl.h, hl.w) } else { (hl.w, hl.h) };
                assert_eq!(thickness, expected);
                assert_eq!(len, along - if along > TRAY_W { 6.0 } else { 4.0 });
                assert_eq!(hl.x + hl.w / 2.0, cell.x + w / 2.0);
                assert_eq!(hl.y + hl.h / 2.0, cell.y + h / 2.0);
            }
        }
    }
}

#[test]
fn the_start_logo_takes_the_accent_or_windows_blue() {
    assert_eq!(logo_colours(StartLogo::Accent, MIC_TEST_ACCENT), [MIC_TEST_ACCENT; 4]);
    let blue = logo_colours(StartLogo::Windows, MIC_TEST_ACCENT);
    // Light at the top left, darkest at the bottom right, all blue.
    assert!(blue[0].2 >= blue[1].2 && blue[1].2 >= blue[3].2);
    assert!(blue[0].1 > blue[3].1);
    assert!(blue.iter().all(|c| c.2 > c.0 && c.3 == 0xFF));
}

#[test]
fn the_rim_runs_round_both_corners_without_a_gap() {
    let body = RectF { x: 2.0, y: 10.0, w: 40.0, h: 200.0 };
    for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
        let pts = rim_path(body, 14.0, 0.5, side);
        // Depth below the lit side, and distance along it.
        let at = |v: &Vector2| match side {
            Side::Left => (42.0 - v.x, v.y - 10.0, 200.0),
            Side::Right => (v.x - 2.0, v.y - 10.0, 200.0),
            Side::Top => (210.0 - v.y, v.x - 2.0, 40.0),
            Side::Bottom => (v.y - 10.0, v.x - 2.0, 40.0),
        };
        let (first, last) = (at(&pts[0]), at(&pts[pts.len() - 1]));
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(near(first.0, 14.0) && near(first.1, 0.5), "{side:?} {first:?}");
        assert!(near(last.0, 14.0) && near(last.1, last.2 - 0.5), "{side:?} {last:?}");
        assert!(pts.iter().map(at).any(|(d, a, _)| near(d, 0.5) && near(a, 14.0)), "{side:?}");
        // Every point stays inside the glass's rounded corners.
        for (d, a, len) in pts.iter().map(at) {
            let into = a.min(len - a);
            if d < 14.0 && into < 14.0 {
                let r = ((14.0 - d).powi(2) + (14.0 - into).powi(2)).sqrt();
                assert!((r - 13.5).abs() < 1e-3, "{side:?} {r}");
            }
        }
    }
}

#[test]
fn shoulders_meet_the_body_on_a_whole_pixel_at_every_scale() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25] {
        let px = whole_px_dip(SHOULDER, scale) * scale;
        assert!((px - px.round()).abs() < 1e-3, "{scale}: {px}");
        assert!((px - SHOULDER * scale).abs() <= 0.51, "{scale}: {px}");
    }
}

#[test]
fn the_chevron_points_into_the_screen_and_back_when_open() {
    let (up, down, left, right) = ('\u{E96D}', '\u{E96E}', '\u{E96F}', '\u{E970}');
    assert_eq!(chevron_glyph(Side::Bottom, false), up);
    assert_eq!(chevron_glyph(Side::Bottom, true), down);
    assert_eq!(chevron_glyph(Side::Top, false), down);
    assert_eq!(chevron_glyph(Side::Left, false), right);
    assert_eq!(chevron_glyph(Side::Left, true), left);
    assert_eq!(chevron_glyph(Side::Right, false), left);
}

#[test]
fn a_secondary_dock_without_a_tray_keeps_only_the_clock_after_apps() {
    let make = || BarScene {
        clock: Some(("16:00".into(), "17/12/2026".into())),
        accent: Theme::default().accent, hover: None, search: true, start: true, start_logo: StartLogo::Accent,
        mic: Some(Mic { muted: false, in_use: false }),
        lang: Some(super::super::lang::LangLabel { lang: "ZHO".into(), region: "CN".into() }),
        battery: Some((80, true)), net: Some(Net::Wired), net_rates: Some((1.0, 2.0)),
        sound: Some(Sound::of(0.5, false)), quick: true, tray: vec![None], chevron: Some(false),
        desktop: true, desktop_line: true,
        tasks: vec![TaskCell { icon: None, large: None, running: true, active: false, flashing: false, badge: None }],
    };
    let main = make().with_tray(true);
    let second = make().with_tray(false);
    assert!(main.mic.is_some() && main.quick && main.desktop && main.tray.len() == 1);
    assert_eq!(second.clock, main.clock);
    assert!(second.start && second.search && second.tasks.len() == 1);
    assert!(second.tray.is_empty() && second.chevron.is_none());
    assert!(second.mic.is_none() && second.lang.is_none() && second.battery.is_none());
    assert!(second.net.is_none() && second.net_rates.is_none() && second.sound.is_none());
    assert!(!second.quick && !second.desktop && !second.desktop_line);
}

#[test]
fn hits_find_the_part_under_the_pointer() {
    let parts = layout_dock(48.0, 1536.0, false, Contents { battery: true, clock: true, ..Contents::default() }, BUTTON_W);
    let hits = hits_of(&parts);
    assert_eq!(hit_at(&hits, parts.start.x + 1.0, 24.0), Some(BarHit::Start));
    assert_eq!(hit_at(&hits, parts.battery.unwrap().x + 1.0, 24.0), Some(BarHit::Battery));
    assert_eq!(parts.mic, None);
    let theme = Theme::default();
    let look = |muted, in_use| mic_look(Mic { muted, in_use }, MIC_TEST_ACCENT, &theme);
    assert_eq!((look(true, true), look(false, true)), ((GLYPH_MIC_OFF, MUTED), (GLYPH_MIC, MIC_TEST_ACCENT)));
    assert_eq!(look(false, false), (GLYPH_MIC, theme.text));
    assert_eq!(hit_at(&hits, parts.clock.unwrap().x + 1.0, 24.0), Some(BarHit::Clock));
    assert_eq!(hit_at(&hits, parts.divider.x + 1.0, 24.0), None);
    assert_eq!(hit_at(&hits, 1.0, 24.0), None);
    let parts = layout_dock(48.0, 1536.0, false, Contents { desktop: true, ..Contents::default() }, BUTTON_W);
    assert_eq!(hit_at(&hits_of(&parts), parts.desktop.unwrap().x + 1.0, 24.0), Some(BarHit::Desktop));
    assert_eq!(hit_at(&hits_of(&parts), parts.len - 0.5, 24.0), Some(BarHit::Desktop), "to the very end");
}

#[test]
fn a_grown_icon_stays_inside_its_highlight_and_both_inside_the_dock() {
    for thick in [32.0, 36.0, 48.0, 72.0] {
        let cell = RectF { x: 0.0, y: 100.0, w: thick + Lens::full(0.0).swell(), h: 36.0 };
        let hl = highlight_rect(cell, Side::Left, 1.0 + GROWTH);
        let icon = centred(cell, ICON * (1.0 + GROWTH));
        assert!(hl.x >= cell.x + HIGHLIGHT_EDGE && hl.x + hl.w <= cell.x + cell.w - HIGHLIGHT_EDGE, "{thick}");
        assert!(icon.x >= hl.x + 3.0 && icon.y >= hl.y + 3.0, "{thick}");
    }
}

#[test]
fn the_highlight_is_a_square_around_the_icon_clear_of_the_pill() {
    // Every thickness Settings offers, on every side.
    for thick in [32.0, 40.0, 48.0, 72.0] {
        for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
            let cell = if side.is_vertical() { RectF { x: 0.0, y: 100.0, w: thick, h: 36.0 } } else { RectF { x: 100.0, y: 0.0, w: 36.0, h: thick } };
            let (hl, icon) = (highlight_rect(cell, side, 1.0), centred(cell, ICON));
            let mid = |r: RectF| (r.x + r.w / 2.0, r.y + r.h / 2.0);
            assert_eq!((hl.w, mid(hl)), (hl.h, mid(icon)), "{thick} {side:?}");
            assert!(hl.w >= ICON + 4.0);
            let pill = pill_rect(cell, side, true, 1.0);
            let apart = pill.x + pill.w <= hl.x || hl.x + hl.w <= pill.x || pill.y + pill.h <= hl.y || hl.y + hl.h <= pill.y;
            assert!(apart, "{thick} {side:?}: {pill:?} {hl:?}");
            assert!(pill.x >= cell.x && pill.y >= cell.y && pill.x + pill.w <= cell.x + cell.w && pill.y + pill.h <= cell.y + cell.h);
        }
    }
    // Narrow tray cells keep a gap between neighbours.
    assert_eq!(highlight_rect(RectF { x: 0.0, y: 0.0, w: 40.0, h: 30.0 }, Side::Left, 1.0).w, 26.0);
}

#[test]
fn larger_icons_fit_in_the_dock_and_their_highlight() {
    assert_eq!(icon_scale(1.0, 48.0), 1.0);
    assert_eq!(icon_scale(1.3, 48.0), 1.3);
    // A thin dock has no room for them; never smaller than usual.
    assert_eq!(icon_scale(1.5, 32.0), 1.0);
    for thick in [32.0, 40.0, 48.0, 72.0] {
        for chosen in [1.0, 1.2, 1.5] {
            let k = icon_scale(chosen, thick);
            let cell = RectF { x: 100.0, y: 0.0, w: BUTTON_W * k, h: thick };
            let (hl, icon) = (highlight_rect(cell, Side::Bottom, k), centred(cell, ICON * k));
            assert!(hl.y >= HIGHLIGHT_EDGE && hl.y + hl.h <= thick - HIGHLIGHT_EDGE, "{thick} {chosen}");
            if k > 1.0 {
                assert!(icon.x >= hl.x + 2.9 && icon.y >= hl.y + 2.9, "{thick} {chosen}: {hl:?} {icon:?}");
            }
        }
    }
}

#[test]
fn the_speed_sits_in_the_middle_of_its_cell_with_even_sides() {
    use super::super::layout::{SPEED_LEN, TRAY_W};
    let cell = RectF { x: 200.0, y: 0.0, w: TRAY_W + SPEED_LEN, h: 48.0 };
    // "↓ 2K", "↓ 640K", "↓ 99.9M".
    for text_w in [22.0, 32.0, SPEED_TEXT_MAX] {
        let (icon, text) = speed_spots(cell, true, text_w);
        let (before, after) = (icon.x - cell.x, cell.x + cell.w - text - text_w);
        assert!((before - after).abs() < 0.01, "{text_w}: {before} {after}");
        assert!(before >= WIDE_INSET + 4.0, "{text_w}: room inside the highlight, {before}");
        assert_eq!(text - (icon.x + icon.w), SPEED_GAP);
    }
    // Without the icon the lines alone sit in the middle.
    use super::super::layout::SPEED_ALONE_LEN;
    let cell = RectF { w: SPEED_ALONE_LEN, ..cell };
    for text_w in [22.0, SPEED_TEXT_MAX] {
        let (_, text) = speed_spots(cell, false, text_w);
        let (before, after) = (text - cell.x, cell.x + cell.w - text - text_w);
        assert!((before - after).abs() < 0.01 && before >= WIDE_INSET + 3.0, "{text_w}: {before} {after}");
    }
}

#[test]
fn the_battery_sits_in_the_middle_of_its_highlight() {
    for thick in [32.0, 36.0, 48.0, 72.0] {
        let swollen = thick + Lens::full(0.0).swell();
        let cell = RectF { x: 100.0, y: 0.0, w: super::super::layout::BATTERY_LEN, h: swollen };
        let hl = tray_highlight(cell, Side::Bottom);
        // As tall as the arrow's and the microphone's, at the same height.
        let next = tray_highlight(RectF { w: TRAY_W, ..cell }, Side::Bottom);
        assert_eq!((hl.y, hl.h), (next.y, next.h), "{thick}");
        // "7%", "78%", "100%".
        for text_w in [17.0, 24.0, 31.0] {
            let (icon, text) = battery_spots(cell, text_w);
            let (before, after) = (icon.x - hl.x, hl.x + hl.w - text - text_w);
            assert!((before - after).abs() < 0.01 && before >= 3.0, "{thick} {text_w}: {before} {after}");
        }
    }
    // A vertical tray keeps the same inset from the two sides.
    let cell = RectF { x: 0.0, y: 100.0, w: 46.0, h: 40.0 };
    assert_eq!(tray_highlight(cell, Side::Left), RectF { x: 4.0, y: 103.0, w: 38.0, h: 34.0 });
}

#[test]
fn the_running_pill_faces_the_screen_edge_and_grows_when_active() {
    let v = RectF { x: 0.0, y: 100.0, w: 40.0, h: 36.0 };
    assert_eq!(pill_rect(v, Side::Left, true, 1.0), RectF { x: 1.5, y: 110.0, w: 3.0, h: 16.0 });
    assert_eq!(pill_rect(v, Side::Right, false, 1.0), RectF { x: 35.5, y: 115.0, w: 3.0, h: 6.0 });
    let h = RectF { x: 100.0, y: 0.0, w: 36.0, h: 40.0 };
    assert_eq!(pill_rect(h, Side::Bottom, false, 1.0), RectF { x: 115.0, y: 35.5, w: 6.0, h: 3.0 });
    assert_eq!(pill_rect(h, Side::Top, true, 1.0), RectF { x: 110.0, y: 1.5, w: 16.0, h: 3.0 });
}

#[test]
fn a_cell_maps_to_screen_pixels_from_the_window_corner() {
    let win = RectI { left: 10, top: 447, right: 70, bottom: 633 };
    let cell = RectF { x: 0.0, y: 50.0, w: 48.0, h: 44.0 };
    assert_eq!(cell_on_screen(win, cell, 1.25), RectI { left: 10, top: 510, right: 70, bottom: 565 });
}

#[test]
fn a_dock_gone_down_stays_in_its_window_while_out() {
    let window = RectI { left: 700, top: 1010, right: 1220, bottom: 1070 };
    let rest = RectI { left: 760, top: 1016, right: 1160, bottom: 1070 };
    assert!(settles_in(window, rest, Place::Out), "no window move: no jump");
    assert!(!settles_in(rest, window, Place::Out), "bigger: the window must grow");
    assert!(!settles_in(window, rest, Place::Tucked) && !settles_in(window, rest, Place::Gone));
    assert_eq!(region_in(rest, window), RectI { left: 60, top: 6, right: 460, bottom: 60 });
}

#[test]
fn the_show_desktop_line_is_in_the_middle_of_its_light() {
    let middle = |r: RectF| (r.x + r.w / 2.0, r.y + r.h / 2.0);
    for (side, strip) in [(Side::Bottom, RectF { x: 500.0, y: 0.0, w: 22.0, h: 48.0 }), (Side::Left, RectF { x: 0.0, y: 500.0, w: 48.0, h: 22.0 })] {
        let light = wide_highlight(without_the_end(to_the_end(strip), side), side, 42.0);
        assert_eq!(middle(light), middle(desktop_mark(strip, side)), "{side:?}");
    }
}

#[test]
fn growing_and_shrinking_tell_apart() {
    let big = RectI { left: 700, top: 1010, right: 1220, bottom: 1070 };
    let small = RectI { left: 760, top: 1010, right: 1160, bottom: 1070 };
    assert!(contains(big, small) && !contains(small, big) && contains(big, big));
    assert_eq!(offset_in(small, big), Vector2 { x: 60.0, y: 0.0 });
}

const THICK: f32 = 48.0;

/// The dock with made-up apps, at the bottom of `h` DIP.
fn picture(name: &str, h: f32, lens: impl Fn(f32) -> Lens) {
    use crate::ui::painter::shot;
    let app = |p: &mut Painter, glyph, c, (running, active), badge: Option<&str>| TaskCell {
        icon: Some(shot::app_icon(p, 40, glyph, c)),
        large: Some(shot::app_icon(p, 80, glyph, c)),
        badge: badge.map(Into::into),
        running,
        active,
        flashing: false,
    };
    let contents = Contents {
        search: true, tasks: 8, chevron: true, mic: true, lang: true, net: true,
        net_speed: true, battery: true, clock: true, desktop: true, ..Contents::default()
    };
    let w = layout_dock(THICK, 1200.0, false, contents, BUTTON_W).len.ceil();
    let lens = lens(w);
    let thick = THICK + lens.swell();
    let parts = layout_dock(thick, 1200.0, false, contents, BUTTON_W).moved(0.0, h - thick);
    shot::clear(name, w as u32, h as u32, |p| {
        let tasks = vec![
            app(p, '\u{E8B7}', Rgba(0xEA, 0xB3, 0x08, 0xFF), (true, false), None),
            app(p, '\u{E774}', Rgba(0x3B, 0x82, 0xF6, 0xFF), (true, true), None),
            app(p, '\u{E715}', Rgba(0x0E, 0xA5, 0xA5, 0xFF), (true, false), Some("3")),
            app(p, '\u{E8D6}', Rgba(0xF9, 0x73, 0x55, 0xFF), (true, false), None),
            app(p, '\u{E91B}', Rgba(0xA8, 0x55, 0xF7, 0xFF), (false, false), None),
            app(p, '\u{E70B}', Rgba(0x64, 0x74, 0x8B, 0xFF), (false, false), None),
            app(p, '\u{E756}', Rgba(0x22, 0x2A, 0x3A, 0xFF), (true, false), None),
            app(p, '\u{E7FC}', Rgba(0x22, 0xC5, 0x5E, 0xFF), (false, false), None),
        ];
        let theme = Theme::default();
        let scene = BarScene {
            clock: Some(super::super::clock::clock_text()),
            accent: theme.accent,
            hover: None,
            search: true,
            mic: Some(Mic { muted: false, in_use: false }),
            lang: Some(super::super::lang::LangLabel { lang: "ENG".into(), region: "IN".into() }),
            start_logo: StartLogo::Accent,
            start: true,
            battery: Some((84, false)),
            net: Some(Net::Wifi(Some(3))),
            net_rates: Some((250.0, 125.0)),
            sound: Some(Sound::of(0.5, false)),
            quick: false,
            tasks,
            tray: Vec::new(),
            chevron: Some(false),
            desktop: true,
            desktop_line: true,
        };
        let look = Look { theme: &theme, side: Side::Bottom, lens, hair: 0.5, icons: 1.0, radius: DOCK_RADIUS };
        paint(p, &parts, RectF { x: 0.0, y: h - thick, w, h: thick }, &scene, &look);
    });
}

#[test]
#[ignore = "a picture for the README"]
fn picture_dock() {
    picture("dock", THICK, |_| Lens::default());
}

/// The pointer going along the dock: from 0.08 to 0.68 of it.
#[test]
#[ignore = "for scripts/film.py"]
fn film_dock() {
    const FRAMES: u32 = 44;
    for i in 0..FRAMES {
        let strength = (i.min(FRAMES - 1 - i) as f32 / 4.0).min(1.0);
        picture(&format!("film-dock-{i:03}"), THICK + 10.0, |w| Lens { at: w * (0.08 + 0.6 * i as f32 / (FRAMES - 1) as f32), strength, on: true });
    }
}
