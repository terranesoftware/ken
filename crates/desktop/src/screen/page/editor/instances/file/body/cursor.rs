use carreau::{Rect, rect::Border};

use crate::screen::page::editor::components::pane::components::body::components::Cursor;

pub(super) fn cursor() -> Cursor {
    Cursor {
        band: |layout, palette, top, x| Rect {
            backdrop: palette.cl.rect(),
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [(x + 63.0) * layout.s, (89.0 + top) * layout.s],
            size: [(layout.w - (x + 63.0)) * layout.s, 26.0 * layout.s]
        },
        caret: |layout, backdrop, [cx, top], x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 1.0 * layout.s, 0.0),
            position: [(x + 87.0 + cx - 2.0) * layout.s, (89.0 + top) * layout.s],
            size: [2.0 * layout.s, 26.0 * layout.s]
        }
    }
}