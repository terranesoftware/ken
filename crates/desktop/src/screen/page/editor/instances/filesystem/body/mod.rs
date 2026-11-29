mod cursor;
use cursor::cursor;

mod gutter;
use gutter::gutter;

use std::str::from_utf8;

use carreau::{Rect, rect::Border};

use crate::screen::page::editor::{components::pane::components::Body, render::area};

pub(super) fn body(listing: &[u8]) -> Body {
    Body::new(
        cursor(),
        gutter(),
        |layout, backdrop, x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [(x + 40.0) * layout.s, 67.0 * layout.s],
            size: [(layout.fw - 40.0) * layout.s, (layout.h - 67.0) * layout.s]
        },
        (from_utf8(listing).unwrap(), |buffer, layout, ink, x| area(buffer, x + 54.0, 89.0, x + layout.fw, layout.s, ink))
    )
}