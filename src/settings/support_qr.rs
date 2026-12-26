//! The WeChat support poster shown over the Settings window.
//!
//! The picture is embedded in the binary (as the app icon is), so supporting
//! the project needs no network and no files beside the exe. WIC decodes it
//! once and each draw uploads it to the window's Direct2D context.

use std::sync::OnceLock;

use crate::config::Rgba;
use crate::i18n::tr;
use crate::layout::RectF;
use crate::ui::painter::{Align, Painter, TextStyle};

use super::widgets::{self, Pointer, WHITE, faint};

/// The WeChat Pay poster as delivered (1377 × 1876).
const POSTER: &[u8] = include_bytes!("../../res/wechat-support.png");
const POSTER_W: f32 = 1377.0;
const POSTER_H: f32 = 1876.0;
/// Decode a little above the largest on-screen size so it stays crisp on high-DPI windows.
const DECODE_PX: u32 = 1024;
/// Room inside the card left and right of the poster.
const CARD_PAD: f32 = 20.0;
/// The widest the poster shows at the default window height.
const POSTER_MAX_W: f32 = 356.0;
/// Space above the poster inside the card (title and subtitle).
const HEAD: f32 = 74.0;
/// Space below the poster inside the card (closing hint).
const FOOT: f32 = 34.0;
/// Kept clear around the card when the window allows.
const WINDOW_MARGIN: f32 = 14.0;

static PIXELS: OnceLock<Option<(u32, u32, Vec<u8>)>> = OnceLock::new();

fn pixels() -> Option<&'static (u32, u32, Vec<u8>)> {
    PIXELS.get_or_init(|| crate::render::image::decode_pixels(POSTER, DECODE_PX).ok()).as_ref()
}

/// Where the modal card, the poster and the close button sit in a client area.
#[derive(Clone, Copy, Debug)]
pub struct Modal {
    pub card: RectF,
    pub poster: RectF,
    pub close: RectF,
}

impl Modal {
    /// Centres the card in `size`; the poster shrinks on short windows so the
    /// whole card still fits with a margin.
    pub fn at((w, h): (f32, f32)) -> Self {
        let tallest = POSTER_MAX_W * POSTER_H / POSTER_W;
        let room = (h - 2.0 * WINDOW_MARGIN - HEAD - FOOT).max(160.0);
        let poster_h = room.min(tallest);
        let poster_w = poster_h * POSTER_W / POSTER_H;
        let card_w = poster_w + 2.0 * CARD_PAD;
        let card_h = HEAD + poster_h + FOOT;
        let card = RectF { x: ((w - card_w) / 2.0).max(6.0), y: ((h - card_h) / 2.0).max(6.0), w: card_w, h: card_h };
        let poster = RectF { x: card.x + CARD_PAD, y: card.y + HEAD, w: poster_w, h: poster_h };
        let close = RectF { x: card.x + card.w - 42.0, y: card.y + 12.0, w: 30.0, h: 30.0 };
        Self { card, poster, close }
    }
}

/// Dims the window and draws the support card.
pub fn draw(p: &mut Painter, ptr: &Pointer, modal: &Modal, size: (f32, f32)) {
    p.round_rect(RectF { x: 0.0, y: 0.0, w: size.0, h: size.1 }, 0.0, Rgba(0, 0, 0, 0x99));
    let shadow = RectF { y: modal.card.y + 8.0, h: modal.card.h, ..modal.card };
    p.round_rect(shadow, 14.0, Rgba(0, 0, 0, 0x55));
    p.round_rect(modal.card, 12.0, Rgba(0x26, 0x26, 0x29, 0xFA));
    p.sheen(modal.card, 12.0, WHITE, 0x12);
    p.round_rect_stroke(modal.card, 12.0, 1.0, faint(0x26));

    let text_x = modal.card.x + CARD_PAD;
    let title = TextStyle { size: 18.0, weight: 600, color: WHITE, ..TextStyle::default() };
    p.text(tr("Support LumenPerch"), RectF { x: text_x, y: modal.card.y + 16.0, w: modal.card.w - 2.0 * CARD_PAD - 34.0, h: 26.0 }, &title);
    let sub = TextStyle { size: 12.5, color: faint(0xA8), ..TextStyle::default() };
    p.text(tr("Scan with WeChat to support LumenPerch"), RectF { x: text_x, y: modal.card.y + 46.0, w: modal.card.w - 2.0 * CARD_PAD, h: 18.0 }, &sub);

    if let Some((w, h, px)) = pixels()
        && let Ok(bmp) = crate::render::image::bitmap_from_pbgra(&p.ctx, *w, *h, px)
    {
        p.image(&bmp, modal.poster, 10.0);
    } else {
        let oops = TextStyle { size: 12.0, color: faint(0xCC), align: Align::Center, ..TextStyle::default() };
        p.text(tr("Windows' picture support is missing"), RectF { y: modal.poster.y + modal.poster.h / 2.0 - 10.0, h: 20.0, ..modal.poster }, &oops);
    }

    let foot = TextStyle { size: 11.5, color: faint(0x80), align: Align::Center, ..TextStyle::default() };
    p.text(
        tr("Click outside or press Esc to close"),
        RectF { x: text_x, y: modal.poster.y + modal.poster.h + 8.0, w: modal.card.w - 2.0 * CARD_PAD, h: 16.0 },
        &foot,
    );

    widgets::cross(p, ptr, modal.close, 10.0);
}