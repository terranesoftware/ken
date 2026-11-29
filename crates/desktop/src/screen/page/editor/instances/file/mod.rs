mod background;
use background::background;

mod body;
use body::body;

mod heading;
use heading::heading;

use crate::screen::{Palette, page::editor::Pane};

pub(crate) fn file(
    name: &str,
    palette: &Palette,
    path: &str,
    text: &str
) -> Pane {
    Pane {
        background,
        body: body(text),
        heading: heading(name, palette, path)
    }
}