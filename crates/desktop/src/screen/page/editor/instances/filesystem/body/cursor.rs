use carreau::{Rect, rect::Border};

use crate::screen::page::editor::components::pane::components::body::components::Cursor;

pub(super) fn cursor() -> Cursor {
    Cursor {
        band: |layout, palette, top, x| Rect {
            backdrop: palette.selected.rect(),
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [(x + 40.0) * layout.s, (89.0 + top) * layout.s],
            size: [(layout.fw - 40.0) * layout.s, 26.0 * layout.s]
        },
        // Pinned to the band's left edge
        caret: |layout, backdrop, [cx, top], x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 1.0 * layout.s, 0.0),
            position: [(x + 54.0 + cx) * layout.s, (89.0 + top) * layout.s],
            size: [2.0 * layout.s, 26.0 * layout.s]
        }
    }
}