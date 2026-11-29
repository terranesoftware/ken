use carreau::{Rect, rect::Border};

use crate::screen::{Palette, page::editor::{components::pane::components::Heading, render::area}};

pub(super) fn heading(
    name: &str,
    palette: &Palette,
    path: &str
) -> Heading {
    Heading::new(
        (name, |buffer, layout, ink, x| area(buffer, x + 18.0, 42.0, layout.w - 18.0, layout.s, ink)),
        palette,
        (path, |buffer, layout, ink, x| area(buffer, x + 18.0, 21.0, layout.w - 18.0, layout.s, ink)),
        |layout, backdrop, x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [x * layout.s, 65.0 * layout.s],
            size: [(layout.w - x) * layout.s, 2.0 * layout.s]
        }
    )
}