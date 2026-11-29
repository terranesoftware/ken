use carreau::{Rect, rect::Border};

use crate::screen::page::editor::{components::pane::components::body::components::Gutter, render::area};

pub(super) fn gutter() -> Gutter {
    Gutter::new(
        |buffer, layout, ink, x| area(buffer, x, 89.0, x + 61.0, layout.s, ink),
        |layout, backdrop, x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [(x + 61.0) * layout.s, 67.0 * layout.s],
            size: [2.0 * layout.s, (layout.h - 67.0) * layout.s]
        },
        51.0
    )
}