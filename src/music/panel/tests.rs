//! Tests for `src/music/panel.rs`, kept in a child module so they see the same private items.

use super::*;
use crate::ui::painter::shot;

#[test]
fn no_lyrics_note_shows_only_after_a_lookup_found_none() {
    let line = LyricLine { at_ms: 0, text: "la".into() };
    assert_eq!(lyric_note(true, Some(&Vec::new())), Some(NO_LYRICS));
    assert_eq!(lyric_note(true, Some(&vec![line])), None);
    assert_eq!(lyric_note(true, None), None);
    assert_eq!(lyric_note(false, Some(&Vec::new())), None);
}

#[test]
fn live_lyric_handles_before_first_mid_track_instrumental_and_last_line() {
    let l = |at_ms, text: &str| LyricLine { at_ms, text: text.into() };
    let lines = [
        l(5_000, "First line"),
        l(9_000, "   "),
        l(12_000, "Second line"),
        l(15_000, "Final line"),
    ];
    // Empty input yields nothing.
    assert_eq!(live_lyric(&[], 1_000), (None, None));
    // Before first timestamp: no line yet, one-shot wait until first line.
    assert_eq!(live_lyric(&lines, 2_000), (None, Some(3_000)));
    // Exact boundary on first line: shows line and exact wait to next.
    assert_eq!(live_lyric(&lines, 5_000), (Some("First line".into()), Some(4_000)));
    // Very close to next boundary: wait is clamped to MIN_LYRIC_DELAY_MS.
    assert_eq!(live_lyric(&lines, 8_950), (Some("First line".into()), Some(MIN_LYRIC_DELAY_MS)));
    // Empty/whitespace instrumental line falls back to None while still scheduling next.
    assert_eq!(live_lyric(&lines, 9_500), (None, Some(2_500)));
    // Last line has no next boundary.
    assert_eq!(live_lyric(&lines, 15_000), (Some("Final line".into()), None));
    assert_eq!(live_lyric(&lines, 25_000), (Some("Final line".into()), None));
}

#[test]
fn closed_island_live_lyric_requires_both_flags_and_playing() {
    let mut m = playing();
    // Disabled by default (closed_lyrics_on == false): no lyric or timer.
    let live = m.live().expect("playing");
    assert_eq!(live.lyric, None);
    assert_eq!(live.next_lyric_ms, None);

    // Both flags on while playing: populates current lyric and delay to next line.
    m.closed_lyrics_on = true;
    let live = m.live().expect("playing");
    assert_eq!(live.lyric.as_deref(), Some("And the lights come on below"));
    assert!(live.next_lyric_ms.is_some());

    // Main lyrics flag off: clears closed lyric even if closed_lyrics_on is true.
    m.lyrics_on = false;
    let live = m.live().expect("playing");
    assert_eq!(live.lyric, None);
    assert_eq!(live.next_lyric_ms, None);

    // Paused: live() itself is None.
    m.lyrics_on = true;
    m.snap.as_mut().unwrap().playing = false;
    assert!(m.live().is_none());
}

#[test]
fn redraws_fast_only_while_playing_or_a_press_fades() {
    assert_eq!(frame_interval(true, None), Some(FRAME_MS));
    assert_eq!(frame_interval(false, None), None);
    assert_eq!(frame_interval(false, Some(50)), Some(FRAME_MS));
    assert_eq!(frame_interval(false, Some(PRESS_MS + 1)), None);
}

#[test]
fn press_glow_fades_out() {
    assert_eq!(press_glow(0), Some(1.0));
    let mid = press_glow(PRESS_MS / 2).unwrap();
    assert!(mid > 0.0 && mid < 1.0);
    assert_eq!(press_glow(PRESS_MS), None);
}

#[test]
fn wave_phase_advances_with_time() {
    assert!(wave_phase(100) != wave_phase(400));
    assert!((0.0..std::f32::consts::TAU).contains(&wave_phase(123_456)));
}

#[test]
fn skipping_restarts_the_bar_at_once() {
    for a in [MusicAction::Next, MusicAction::Prev] {
        let mut s = MediaSnapshot {
            playing: true,
            position_ms: 90_000,
            duration_ms: 200_000,
            updated_at_ms: 1_000,
            rate: 1.0,
            ..Default::default()
        };
        local_update(&mut s, a, 5_000);
        assert_eq!(estimate_position(&s, 5_000), 0);
    }
}

#[test]
fn time_formats_as_minutes_and_hours() {
    // Both change at the same moment.
    assert_eq!((left_ms(10_700, 2_999), left_ms(10_700, 3_000), left_ms(0, 5)), (8_000, 7_000, 0));
    assert_eq!(fmt_time(0), "0:00");
    assert_eq!(fmt_time(187_400), "3:07");
    assert_eq!(fmt_time(3_725_000), "1:02:05");
}

#[test]
fn app_names_are_friendly() {
    assert_eq!(app_name("Spotify.exe"), "Spotify");
    assert_eq!(app_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), "Spotify");
    assert_eq!(app_name("Chrome"), "Chrome");
    assert_eq!(app_name("Opera.exe"), "Opera");
    assert_eq!(app_name("MSEdge"), "Edge");
    assert_eq!(app_name("308046B0AF4A39CB"), "Firefox");
    assert_eq!(app_name("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"), "Media Player");
    assert_eq!(app_name("vlc.exe"), "Vlc");
}

#[test]
fn the_player_row_is_found_by_program_name() {
    let app = |key: &str| AppVolume { key: key.into(), name: String::new(), level: 0.5, muted: false, active: true };
    let apps = vec![app(r"c:\apps\Spotify.exe"), app(r"c:\apps\chrome.exe"), app(r"c:\apps\msedge.exe"), app(r"c:\apps\firefox.exe")];
    let key = |id| player_row(&apps, id, true).map(|r| r.key.as_str());
    assert_eq!(key("Spotify.exe"), Some(r"c:\apps\Spotify.exe"));
    assert_eq!(key("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"), Some(r"c:\apps\Spotify.exe"));
    assert_eq!(key("Chrome"), Some(r"c:\apps\chrome.exe"));
    assert_eq!(key("MSEdge"), Some(r"c:\apps\msedge.exe"));
    assert_eq!(key("308046B0AF4A39CB"), Some(r"c:\apps\firefox.exe"));
    assert_eq!(key("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"), None);
    assert_eq!(key(""), None);
}

#[test]
fn a_playing_player_that_is_silent_itself_leaves_the_slider_on_the_main_volume() {
    let app = |active| AppVolume { key: r"c:\apps\Spotifast.exe".into(), name: String::new(), level: 0.5, muted: false, active };
    // Its sound comes from another program of its own (#236): only the main volume changes it.
    assert!(player_row(&[app(false)], "Spotifast.exe", true).is_none());
    assert!(player_row(&[app(true)], "Spotifast.exe", true).is_some());
    // Paused, nothing is heard from anyone: its own row stays.
    assert!(player_row(&[app(false)], "Spotifast.exe", false).is_some());
}

fn playing() -> MusicPanel {
    let (tx, _rx) = EventSender::new(Default::default());
    let mut m = MusicPanel::new(tx);
    m.snap = Some(MediaSnapshot {
        app_id: String::new(),
        title: "Evening over the hills".into(),
        artist: "The Paper Lanterns".into(),
        album: "Slow Roads".into(),
        playing: true,
        position_ms: 83_000,
        duration_ms: 214_000,
        updated_at_ms: now_ms(),
        rate: 1.0,
        art: None,
        no_seek: false,
        player: 0,
        players: 1,
    });
    m.art_accent = Some(Rgba(0xFF, 0xA8, 0x8C, 0xFF));
    m.volume = Some((0.62, false));
    m.lyrics_on = true;
    let line = |at_ms, text: &str| LyricLine { at_ms, text: text.into() };
    m.lyrics.push_back((("Evening over the hills".into(), "The Paper Lanterns".into()), vec![line(80_000, "And the lights come on below"), line(88_000, "One by one by one")]));
    m
}

#[test]
fn a_player_that_cant_seek_has_no_bar_to_drag() {
    let seek_bars = |no_seek: bool| {
        let mut m = playing();
        if let Some(s) = m.snap.as_mut() {
            s.no_seek = no_seek;
        }
        let mut n = 0;
        shot::tab(PanelId::Music, |p, area, hits| {
            m.draw(p, area, hits);
            n = hits.iter().filter(|h| matches!(h.action, Action::Music(MusicAction::Seek(_)))).count();
        });
        n
    };
    assert_eq!(seek_bars(false), 1, "a player that seeks: the bar can be dragged");
    assert_eq!(seek_bars(true), 0, "one that can't (#244): the bar only shows where it is");
}

#[test]
fn several_players_can_be_switched_between() {
    let switches = |players: usize| {
        let mut m = playing();
        if let Some(s) = m.snap.as_mut() {
            (s.player, s.players) = (players - 1, players);
        }
        let mut n = 0;
        shot::tab(PanelId::Music, |p, area, hits| {
            m.draw(p, area, hits);
            n = hits.iter().filter(|h| h.action == Action::Music(MusicAction::Switch)).count();
        });
        n
    };
    assert_eq!([switches(1), switches(2), switches(9)], [0, 1, 1]);
}

#[test]
#[ignore = "a picture to look at"]
fn picture_music_players() {
    let mut m = playing();
    if let Some(s) = m.snap.as_mut() {
        (s.app_id, s.player, s.players, s.playing) = ("Spotify.exe".into(), 1, 3, false);
    }
    shot::tab(PanelId::Music, |p, area, hits| {
        m.art = Some(shot::landscape(p, 320, 320, 0));
        m.draw(p, area, hits);
    });
}

#[test]
#[ignore = "a picture for the README"]
fn picture_music() {
    let mut m = playing();
    shot::tab(PanelId::Music, |p, area, hits| {
        m.art = Some(shot::landscape(p, 320, 320, 0));
        m.draw(p, area, hits);
    });
}

#[test]
fn the_title_ends_well_before_the_buttons_at_any_width() {
    for w in [488.0, 504.0, 640.0, 760.0] {
        let area = RectF { x: 16.0, y: 46.0, w, h: 200.0 };
        let (art, text, ctl) = row_boxes(area, 60.0);
        let first_button = ctl.x + ctl.w - PREV_FROM_RIGHT - BUTTON_R;
        assert!(text.x + text.w + TEXT_GAP <= first_button, "{w}");
        assert!(text.x >= art.x + art.w + 16.0 && ctl.x + ctl.w <= area.x + area.w, "{w}");
    }
}

#[test]
fn the_light_on_the_play_button_is_a_ring_around_it() {
    let area = RectF { x: 0.0, y: 0.0, w: 500.0, h: 200.0 };
    shot::take("music-light", 500, 200, |p| {
        let mut hits = Vec::new();
        p.keep_shapes();
        draw_controls(p, area, true, p.theme.accent, None, &mut hits);
        let shapes = p.take_shapes();
        let (x, y) = (area.w - PLAY_FROM_RIGHT, CONTROLS_CY);
        let (light, radius) = crate::ui::hover::target(&hits, &shapes, area, x, y).unwrap();
        assert_eq!((light.x + radius, light.y + radius), (x, y), "around the button's centre");
        assert_eq!((light.w, light.h), (2.0 * radius, 2.0 * radius), "a circle");
        assert!(radius > PLAY_R, "it can be seen around the button");
        // Clear of the buttons beside it and the volume bar under it.
        assert!(hits.iter().all(|h| h.rect == light || h.rect.x + h.rect.w <= light.x || h.rect.x >= light.x + light.w));
        assert!(light.y >= 0.0 && light.y + light.h <= ART - 21.0);
    });
}

#[test]
fn the_play_button_icon_reads_on_light_and_dark_colours() {
    assert_eq!(ink_on(Rgba(0xFF, 0xA8, 0x8C, 0xFF)), ON_ACCENT);
    assert_eq!(ink_on(Rgba(0x2B, 0xE4, 0xEA, 0xFF)), ON_ACCENT);
    assert_eq!(ink_on(Rgba(0x5A, 0x2D, 0x82, 0xFF)), Rgba(0xFF, 0xFF, 0xFF, 0xFF));
}

#[test]
fn the_weight_of_the_skip_icons_is_in_the_middle_of_their_light() {
    for dir in [-1.0, 1.0] {
        // A triangle's weight is a third of the way from its flat side.
        let weight = skip_sides(100.0, 9.0, dir).iter().map(|x| x + dir * 3.0).sum::<f32>() / 2.0;
        assert!((weight - 100.0).abs() < 0.001, "{dir}: {weight}");
    }
}

#[test]
fn the_badge_bars_move_while_playing_and_rest_when_paused() {
    let rest = eq_bars(None);
    assert!(rest.iter().all(|h| *h == rest[0]));
    let (a, b) = (eq_bars(Some(0.4)), eq_bars(Some(2.1)));
    assert_ne!(a, b);
    assert!(a.iter().chain(&b).all(|h| (0.25..=1.0).contains(h)));
}

#[test]
fn step_volume_moves_by_two_percent_per_notch_and_clamps() {
    assert!((step_volume(0.50, 120) - 0.52).abs() < 1e-6);
    assert!((step_volume(0.50, -120) - 0.48).abs() < 1e-6);
    assert!((step_volume(0.50, 60) - 0.51).abs() < 1e-6);
    assert_eq!(step_volume(0.01, -120), 0.0);
    assert_eq!(step_volume(0.99, 120), 1.0);
}

#[test]
fn scrolling_over_the_music_volume_bar_changes_and_unmutes_volume() {
    let mut m = playing();
    m.volume = Some((0.50, true));
    m.volume_bar = Some(RectF { x: 100.0, y: 60.0, w: 120.0, h: 22.0 });
    // Outside the volume bar: wheel does nothing.
    m.on_hover(10.0, 10.0);
    assert!(!m.on_wheel(120));
    assert_eq!(m.volume, Some((0.50, true)));
    // Inside the volume bar: scroll up raises level and unmutes.
    m.on_hover(150.0, 70.0);
    assert!(m.on_wheel(120));
    let (lvl, muted) = m.volume.unwrap();
    assert!((lvl - 0.52).abs() < 1e-6);
    assert!(!muted);
    // Fractional scroll down works and clamps at 0.0.
    assert!(m.on_wheel(-60));
    assert!((m.volume.unwrap().0 - 0.51).abs() < 1e-6);
    m.volume = Some((0.01, false));
    assert!(m.on_wheel(-120));
    assert_eq!(m.volume.unwrap().0, 0.0);
}

#[test]
#[ignore = "a picture to look at"]
fn picture_music_long_title_paused() {
    let mut m = playing();
    if let Some(s) = m.snap.as_mut() {
        s.title = "Evening over the hills (the long version, live)".into();
        s.playing = false;
        s.app_id = "Spotify.exe".into();
    }
    shot::tab_as("tab-music-paused", PanelId::Music, |p, area, hits| {
        m.art = Some(shot::landscape(p, 320, 320, 0));
        m.draw(p, area, hits);
    });
}

/// The wave once round, a picture every 40 ms. It goes by the clock, so
/// each waits a whole round and those 40 ms.
#[test]
#[ignore = "for scripts/film.py; takes a minute"]
fn film_music() {
    // As in the app: the music service needs COM on the thread that drops it.
    let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
    let mut m = playing();
    let start = std::time::Instant::now();
    for i in 0..(WAVE_PERIOD_MS / 40) {
        let at = std::time::Duration::from_millis(i * (WAVE_PERIOD_MS + 40));
        std::thread::sleep(at.saturating_sub(start.elapsed()));
        shot::tab_as(&format!("film-music-{i:03}"), PanelId::Music, |p, area, hits| {
            m.art = Some(shot::landscape(p, 320, 320, 0));
            m.snap.as_mut().unwrap().updated_at_ms = now_ms();
            m.draw(p, area, hits);
        });
    }
}
