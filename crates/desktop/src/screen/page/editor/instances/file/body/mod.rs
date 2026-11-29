mod cursor;
use cursor::cursor;

mod gutter;
use gutter::gutter;

use carreau::{Rect, rect::Border};

use crate::screen::page::editor::{components::pane::components::Body, render::area};

pub(super) fn body(text: &str) -> Body {
    Body::new(
        cursor(),
        gutter(),
        |layout, backdrop, x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [(x + 63.0) * layout.s, 67.0 * layout.s],
            size: [(layout.w - (x + 63.0)) * layout.s, (layout.h - 67.0) * layout.s]
        },
        (text, |buffer, layout, ink, x| area(buffer, x + 87.0, 89.0, layout.w, layout.s, ink))
    )
}