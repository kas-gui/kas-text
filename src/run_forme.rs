// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! RunForme

use crate::fonts::{FaceId, FontSelector, NoFontMatch, Size};
use crate::{DPU, Glyph, RunSpecial, Vec2, shaper};
use icu_properties::{CodePointMapData, props::Script};
use icu_properties::{CodePointSetData, props};
use unicode_bidi::LTR_LEVEL;

#[derive(Clone, Debug)]
enum GlyphStore {
    One(Glyph),
    Many(Vec<Glyph>),
}

impl From<Vec<Glyph>> for GlyphStore {
    fn from(mut glyphs: Vec<Glyph>) -> Self {
        if glyphs.len() == 1 {
            GlyphStore::One(glyphs.remove(0))
        } else {
            GlyphStore::Many(glyphs)
        }
    }
}

enum GlyphStoreIter<'a> {
    One(&'a Glyph),
    Many(&'a [Glyph]),
}

impl<'a> Iterator for GlyphStoreIter<'a> {
    type Item = &'a Glyph;

    fn next(&mut self) -> Option<Self::Item> {
        let next;
        match self {
            GlyphStoreIter::One(g) => {
                next = *g;
                *self = GlyphStoreIter::Many(&[]);
            }
            GlyphStoreIter::Many(s) => {
                if let Some(g) = s.get(0) {
                    next = g;
                    *self = GlyphStoreIter::Many(&s[1..]);
                } else {
                    return None;
                }
            }
        }
        Some(next)
    }
}

impl GlyphStore {
    fn iter(&self) -> impl Iterator<Item = &Glyph> {
        match self {
            Self::One(g) => GlyphStoreIter::One(&g),
            Self::Many(v) => GlyphStoreIter::Many(&v[..]),
        }
    }
}

/// A display for a single run of glyphs
///
/// This is essentially a cut-down [`Forme`], omitting support for run breaking
/// (line-wrapping, bi-directional text and fallback fonts).
///
/// [`Forme`]: crate::Forme
#[derive(Clone, Debug)]
pub struct RunForme {
    /// Sequence of all glyphs, in left-to-right order
    glyphs: GlyphStore,

    /// Font face identifier
    face_id: FaceId,

    /// Font size (pixels/em)
    size: Size,
    dpu: DPU,

    /// Bottom-right corner
    bb: Vec2,
}

impl Default for RunForme {
    fn default() -> Self {
        RunForme {
            glyphs: GlyphStore::Many(vec![]),
            face_id: FaceId::from(0),
            size: Size::from_dpem(0.0),
            dpu: DPU(0.0),
            bb: Vec2::ZERO,
        }
    }
}

impl RunForme {
    /// Construct
    pub fn new(text: &str, font: FontSelector, size: Size) -> Result<Self, NoFontMatch> {
        let mut forme = RunForme::default();
        forme.set_text(text, font, size)?;
        Ok(forme)
    }

    /// Assign text and shape
    pub fn set_text(
        &mut self,
        text: &str,
        font: FontSelector,
        size: Size,
    ) -> Result<(), NoFontMatch> {
        let fonts = crate::fonts::library();
        let script_map = CodePointMapData::<Script>::new();
        let emoji_presentation = CodePointSetData::new::<props::EmojiPresentation>();

        let c = text.chars().next().unwrap_or('\0');

        let script = if emoji_presentation.contains(c) {
            Script::SymbolsEmoji
        } else {
            script_map.get(c)
        };

        let face = if script == Script::SymbolsEmoji {
            fonts.emoji_face_id(&text)?
        } else {
            let font_id = fonts.select_font(&font, script, text)?;
            fonts
                .face_for_char(font_id, None, c)
                .unwrap_or_else(|| fonts.first_face_for(font_id))
        };

        let input = shaper::Input {
            text,
            size,
            base_level: LTR_LEVEL,
            level: LTR_LEVEL,
            script,
        };
        let range = 0..text.len();
        let breaks = Default::default();
        let mut run = shaper::shape(input, range.into(), face, breaks, RunSpecial::None);

        let scale_font = fonts.get_face(run.face_id).scale_by_dpu(run.dpu);
        let ascent = scale_font.ascent();
        if ascent != 0.0 {
            for glyph in run.glyphs.iter_mut() {
                glyph.position.1 += ascent;
            }
        }

        self.glyphs = run.glyphs.into();
        self.face_id = run.face_id;
        self.size = run.size;
        self.dpu = run.dpu;
        self.bb = Vec2(run.no_space_end, ascent - scale_font.descent()).max(Vec2::ZERO);

        Ok(())
    }

    /// Get the size of the required bounding box
    ///
    /// The top-left corner is always [`Vec2::ZERO`].
    pub fn bounding_box(&self) -> Vec2 {
        self.bb
    }

    /// Get the font face
    pub fn face(&self) -> FaceId {
        self.face_id
    }

    /// Get the text size
    pub fn size(&self) -> Size {
        self.size
    }

    /// Get an iterator over glyphs for this run
    ///
    /// Glyphs are yielded in unspecified order.
    pub fn glyphs(&self) -> impl Iterator<Item = &Glyph> + '_ {
        self.glyphs.iter()
    }
}

#[cfg(test)]
#[test]
fn size_of_elts() {
    use std::mem::size_of;
    assert_eq!(size_of::<RunForme>(), 48);
}
