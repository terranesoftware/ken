use std::sync::RwLock;

use glyphon::{Attrs, Buffer, Family, Metrics, Shaping, Weight};
use rand::seq::IndexedRandom;

use crate::screen::{Palette, landing::{Area, FAMILIES, render::text::{area, center}}};

pub(crate) fn name(palette: &Palette) -> RwLock<(Buffer, Area)> {
    RwLock::new((
        {
            let mut buffer = Buffer::new_empty(Metrics::new(100.0, f32::MIN_POSITIVE));
            
            let attrs = Attrs::new().family(Family::Name("Righteous")).weight(Weight::NORMAL);
            
            buffer.set_rich_text([
                ("ken", attrs.clone().color(palette.ink.text())),
                (".", attrs.clone().color(palette.accent.text()))
            ], &attrs, Shaping::Advanced, None);
            
            buffer
        },
        |buffer, layout, ink| area(buffer, center(buffer, layout.w), layout.top, layout.s, ink)
    ))
}