use std::{env::home_dir, path::{MAIN_SEPARATOR, PathBuf}};

use carreau::{Rect, rect::Border};

use crate::screen::{Palette, page::editor::{components::pane::components::Heading, render::area}};

pub(super) fn heading(
    active: &PathBuf,
    palette: &Palette
) -> Heading {
    let folder = active.file_name().map(|name| format!("{}/", name.display())).unwrap_or_default();
    let parent = active.parent().map(|parent| {
        if let Some(home) = home_dir() && let Ok(rest) = parent.strip_prefix(home) {
            format!("~{}{}", MAIN_SEPARATOR, rest.display())
        }
        else {
            parent.to_string_lossy().into_owned()
        }
    }).unwrap_or_default();
    
    Heading::new(
        (&folder, |buffer, layout, ink, x| area(buffer, x + 18.0, 42.0, x + layout.fw - 18.0, layout.s, ink)),
        palette,
        (&parent, |buffer, layout, ink, x| area(buffer, x + 18.0, 21.0, x + layout.fw - 18.0, layout.s, ink)),
        |layout, backdrop, x| Rect {
            backdrop,
            border: Border::new([0.0; 4], 0.0, 0.0),
            position: [x * layout.s, 65.0 * layout.s],
            size: [layout.fw * layout.s, 2.0 * layout.s]
        }
    )
}