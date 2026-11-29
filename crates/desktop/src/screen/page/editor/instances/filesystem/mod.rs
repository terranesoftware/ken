mod background;
use background::background;

mod body;
use body::body;

mod heading;
use heading::heading;

use ken::buffers::Directories;

use crate::screen::{Palette, page::editor::Pane};

pub(crate) fn filesystem(
    directories: &Directories,
    palette: &Palette
) -> Pane {
    let active = directories.active.as_ref().unwrap();
    
    let listing = directories.map.get(&active).unwrap().inner.read(..).unwrap();
    
    Pane {
        background,
        body: body(listing),
        heading: heading(active, palette)
    }
}