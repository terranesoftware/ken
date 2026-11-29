use carreau::{Rect, rect::Border};

use crate::screen::{Palette, page::editor::Layout};

pub(super) fn background(
    layout: Layout,
    palette: &Palette,
    x: f32
) -> Rect {
    Rect {
        backdrop: palette.paper.rect(),
        border: Border::new([0.0; 4], 0.0, 0.0),
        position: [x * layout.s, 0.0],
        size: [(layout.w - x) * layout.s, layout.h * layout.s]
    }
}