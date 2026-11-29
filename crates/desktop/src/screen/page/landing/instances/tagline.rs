use std::sync::RwLock;

use glyphon::{Attrs, Buffer, Family, Metrics, Shaping, Weight};
use rand::seq::IndexedRandom;

use crate::screen::landing::{Area, FAMILIES, render::text::{area, center}};

pub(crate) fn tagline() -> RwLock<(Buffer, Area)> {
    RwLock::new((
        {
            let mut buffer = Buffer::new_empty(Metrics::new(37.5, f32::MIN_POSITIVE));
            
            let attrs = Attrs::new().family(Family::Name("Instrument Serif")).weight(Weight::NORMAL);
            
            buffer.set_text("The text editor is back.", &attrs, Shaping::Advanced, None);
            
            buffer
        },
        |buffer, layout, ink| area(buffer, center(buffer, layout.w), layout.top + 87.5, layout.s, ink)
    ))
}