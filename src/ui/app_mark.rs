//! The app's own icon, drawn inside the Settings and Setup windows.
//!
//! The custom icon is embedded once as resource 1 (`res/lumenperch.ico`), the
//! same image used by the exe, tray and taskbar. Keeping one source avoids the
//! old generic notch mark drifting out of sync with the app identity again.

use std::sync::OnceLock;

use windows::Win32::Foundation::HICON;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW};
use windows::core::PCWSTR;

use crate::config::Rgba;
use crate::layout::RectF;
use crate::ui::painter::Painter;

/// Decode at a little above the largest in-app use so the bitmap stays crisp
/// on high-DPI windows without keeping a 256 px copy around.
const ICON_PX: u32 = 96;

static ICON_PIXELS: OnceLock<Option<(u32, u32, Vec<u8>)>> = OnceLock::new();

fn icon_pixels() -> Option<&'static (u32, u32, Vec<u8>)> {
    ICON_PIXELS
        .get_or_init(|| unsafe {
            let module = GetModuleHandleW(None).ok()?;
            let icon = LoadImageW(Some(module.into()), PCWSTR(1 as _), IMAGE_ICON, 256, 256, LR_DEFAULTCOLOR).ok()?;
            let pixels = crate::render::image::icon_pixels(HICON(icon.0), ICON_PX).ok();
            let _ = DestroyIcon(HICON(icon.0));
            pixels
        })
        .as_ref()
}

/// Draws the custom LumenPerch icon cropped into `r` with rounded corners.
pub fn draw(p: &mut Painter, r: RectF, radius: f32) {
    if let Some((w, h, px)) = icon_pixels()
        && let Ok(bmp) = crate::render::image::bitmap_from_pbgra(&p.ctx, *w, *h, px)
    {
        p.image(&bmp, r, radius);
        return;
    }
    // Test binaries or stripped resources: a small accent tile, never the old
    // upstream notch mark.
    let accent = p.theme.accent;
    p.round_rect(r, radius, Rgba(accent.0, accent.1, accent.2, 0xFF));
    p.circle(r.x + r.w / 2.0, r.y + r.h / 2.0, r.w * 0.16, Rgba(0xFF, 0xFF, 0xFF, 0xFF));
}