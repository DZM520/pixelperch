//! Tests for `src/taskbar/mod.rs`, kept in a child module so they see the same private items.

use super::*;

#[test]
fn a_window_that_flashes_or_comes_forward_before_it_has_a_button_is_read() {
    let known = |h: isize| h == 1;
    // A UAC prompt in the background only flashes (#205).
    assert_eq!(unheard_of(&ShellEvent::Flash(2), known), Some(2));
    assert_eq!(unheard_of(&ShellEvent::Activated(Some(2)), known), Some(2));
    assert_eq!(unheard_of(&ShellEvent::Flash(1), known), None, "it has its button");
    assert_eq!(unheard_of(&ShellEvent::Activated(None), known), None);
    assert_eq!(unheard_of(&ShellEvent::Redraw(2), known), None, "read anyway");
}

/// A preview dock goes from edge to edge in every shape (#108). A crash
/// ends the test run. Run: cargo test live_the_dock_changes_edges -- --ignored
#[test]
#[ignore = "shows docks on screen for a while"]
fn live_the_dock_changes_edges() {
    use crate::config::BarEdge::{Bottom, Left, Right, Top};
    use crate::config::BarShape;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, TranslateMessage};
    let pump = |ms| {
        let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        let mut m = MSG::default();
        while std::time::Instant::now() < until {
            while unsafe { PeekMessageW(&mut m, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    let _queue = crate::ui_thread().unwrap();
    let dev = RenderDevice::new().unwrap();
    let (tx, _rx) = EventSender::new(HWND::default());
    let mut cfg = Config::default();
    cfg.taskbar.preview = true;
    for shape in [BarShape::Notch, BarShape::Island] {
        for hide in [false, true] {
            for (n, edge) in [Top, Bottom, Left, Top, Right, Top, Bottom].into_iter().enumerate() {
                cfg.taskbar = TaskbarCfg { shape, edge, autohide: hide, ..cfg.taskbar.clone() };
                sync(&cfg, &dev, &tx);
                // Also changed again before it has settled.
                pump(if n % 2 == 0 { 40 } else { 500 });
                assert!(HOST.with_borrow(|h| h.as_ref().is_some_and(|h| !h.bars.is_empty())), "{shape:?} {edge:?}");
            }
        }
    }
    shutdown();
}

#[test]
fn the_dock_timers_never_share_an_id() {
    let ids = [TIMER_CLOCK, TIMER_FADE, TIMER_EXPLORER, TIMER_LENS, TIMER_LOOK, TIMER_SPACE, TIMER_DEAD, TIMER_LANG, TIMER_NET, TIMER_LANG_WATCH, TIMER_NET_LIVE, TIMER_TRAY_MENU, TIMER_RAISE];
    let mut seen = std::collections::HashSet::new();
    assert!(ids.iter().all(|i| seen.insert(*i)), "{ids:?}");
    // Win+Space changes it without a reliable word from Windows (#37),
    // and it should show at once (#60).
    assert!(LANG_WATCH_MS <= 300);
}

#[test]
fn only_a_real_dock_takes_over_at_startup() {
    assert!(takes_over(&TaskbarCfg { enabled: true, ..TaskbarCfg::default() }));
    assert!(!takes_over(&TaskbarCfg { enabled: true, preview: true, ..TaskbarCfg::default() }));
    assert!(!takes_over(&TaskbarCfg::default()));
}

#[test]
fn right_click_on_start_opens_windows_quick_link_menu() {
    assert_eq!(right_menu(Some(BarHit::Start)), RightMenu::WinX);
    assert_eq!(right_menu(Some(BarHit::Task(2))), RightMenu::Task(2));
    assert_eq!(right_menu(Some(BarHit::More)), RightMenu::Nothing);
    assert_eq!(right_menu(None), RightMenu::Dock, "an empty part keeps the dock's menu");
    assert_eq!(right_menu(Some(BarHit::Clock)), RightMenu::Dock);
    assert_eq!(WIN_X, [VK_LWIN.0, b'X' as u16]);
}

#[test]
fn a_click_on_the_dock_closes_only_a_menu_it_left_alone() {
    assert!(left_open(Some(1), Some(1)), "a click beside it: closes");
    assert!(!left_open(Some(1), Some(2)), "the click opened another menu");
    assert!(!left_open(Some(1), None), "the click closed it already");
    assert!(!left_open(None, Some(2)), "the click opened it");
}

#[test]
fn the_wheel_turns_the_volume_two_percent_a_notch() {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    assert!(near(volume_after_wheel(0.5, 120), 0.52));
    assert!(near(volume_after_wheel(0.5, -240), 0.46));
    // A touchpad's small steps move it as far as the fingers go.
    assert!(near(volume_after_wheel(0.5, 30), 0.505));
    assert_eq!(volume_after_wheel(0.99, 120), 1.0);
    assert_eq!(volume_after_wheel(0.01, -120), 0.0);
}

#[test]
fn preview_never_hides_windows_taskbar() {
    let t = |enabled, preview| TaskbarCfg { enabled, preview, ..TaskbarCfg::default() };
    assert_eq!(mode_of(&t(true, true)), Some(Mode::Preview));
    assert_eq!(mode_of(&t(false, true)), Some(Mode::Preview));
    assert_eq!(mode_of(&t(true, false)), Some(Mode::Real));
    assert_eq!(mode_of(&t(false, false)), None);
}

#[test]
fn changing_the_status_order_keeps_the_same_bars() {
    let base = TaskbarCfg::default();
    let changed = TaskbarCfg { status_order: vec![crate::config::StatusItem::Clock], ..base.clone() };
    assert!(same_bars(&base, &changed));
}

#[test]
fn pins_redraw_but_size_shape_gap_and_edge_rebuild() {
    use crate::config::BarShape;
    let base = TaskbarCfg::default();
    assert!(same_bars(&base, &TaskbarCfg { pinned: Some(vec![]), ..base.clone() }));
    assert!(!same_bars(&base, &TaskbarCfg { height: 40.0, ..base.clone() }));
    assert!(!same_bars(&base, &TaskbarCfg { shape: BarShape::Island, gap: 0.0, ..base.clone() }));
    // A notch ignores the gap; an island moves with it.
    assert!(same_bars(&base, &TaskbarCfg { gap: 0.0, ..base.clone() }));
    let island = TaskbarCfg { shape: BarShape::Island, ..base.clone() };
    assert!(!same_bars(&island, &TaskbarCfg { gap: 0.0, ..island.clone() }));
    assert!(!same_bars(&base, &TaskbarCfg { edge: crate::config::BarEdge::Left, ..base.clone() }));
    // Turning auto-hide on or off moves windows, not the docks.
    assert!(same_bars(&base, &TaskbarCfg { autohide: false, ..base.clone() }));
}
