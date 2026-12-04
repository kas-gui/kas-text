// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! KAS Rich-Text library — font resolver
//!
//! Many items are copied from font-kit to avoid any public dependency.

use super::{FontStyle, FontWeight, FontWidth};
use fontique::{
    Attributes, Collection, FamilyId, GenericFamily, QueryFamily, QueryFont, QueryStatus, Script,
    SourceCache,
};
use log::debug;
use smallvec::{SmallVec, smallvec};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::{BuildHasher, Hash};

/// A tool to resolve a single font face given a family and style
pub struct Resolver {
    collection: Collection,
    cache: SourceCache,
    /// Cached family selectors:
    families: HashMap<FamilySelector, (FamilySet, usize)>,
}

impl Resolver {
    pub(crate) fn new() -> Self {
        Resolver {
            collection: Collection::new(Default::default()),
            cache: SourceCache::new(Default::default()),
            families: HashMap::new(),
        }
    }

    /// Get a font family name from a [`FamilyId`]
    ///
    /// [`FamilyId`]: https://docs.rs/fontique/latest/fontique/struct.FamilyId.html
    pub fn font_family(&mut self, id: FamilyId) -> Option<&str> {
        self.collection.family_name(id)
    }

    /// Get a font family name for some generic font family
    pub fn font_family_from_generic(&mut self, generic: GenericFamily) -> Option<&str> {
        let id = self.collection.generic_families(generic).next()?;
        self.collection.family_name(id)
    }

    /// Construct a [`FamilySelector`] for the given `families`
    pub fn select_families(&mut self, families: FamilySet) -> FamilySelector {
        let mut set = (families, 0usize);
        loop {
            let hash = self.families.hasher().hash_one(&set);
            let sel = FamilySelector(hash | (1 << 63));

            match self.families.entry(sel) {
                Entry::Vacant(entry) => {
                    entry.insert(set);
                }
                Entry::Occupied(entry) if *entry.get() == set => (),
                Entry::Occupied(_) => {
                    set.1 += 1;
                    continue;
                }
            }

            return sel;
        }
    }

    /// Resolve families from a [`FamilySelector`]
    ///
    /// Returns `None` on error. This should be impossible without unsafely
    /// coercing invalid bit values into a [`FamilySelector`].
    pub fn resolve_families(&self, selector: &FamilySelector) -> Option<FamilySet> {
        if let Some(gf) = selector.as_generic() {
            Some(FamilySet(smallvec![FamilyName::Generic(gf)]))
        } else {
            self.families.get(selector).map(|set| set.0.clone())
        }
    }
}

/// A family name
///
/// With the `serde` feature, this is represented as a string. Generic family
/// names are recognized when deserializing, so a `Named` value matching a
/// generic name will deserialize as `Generic`.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum FamilyName {
    /// A family named with a `String`
    Named(String),
    /// A generic family
    Generic(GenericFamily),
}

impl From<GenericFamily> for FamilyName {
    fn from(gf: GenericFamily) -> Self {
        FamilyName::Generic(gf)
    }
}

impl<'a> From<&'a FamilyName> for QueryFamily<'a> {
    fn from(family: &'a FamilyName) -> Self {
        match family {
            FamilyName::Named(name) => QueryFamily::Named(name),
            FamilyName::Generic(gf) => QueryFamily::Generic(*gf),
        }
    }
}

/// An ordered list of font families to select from.
///
/// With the `serde` feature, a single family is serialized as a string and
/// zero or multiple families as an array of strings. Deserialization accepts
/// either form and requires a self-describing format. Generic names are
/// interpreted as in [`FamilyName`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FamilySet(SmallVec<[FamilyName; 1]>);

impl FamilySet {
    /// An empty family set
    ///
    /// It is not recommended to use an empty set to select fonts, but an empty
    /// set may be useful as a placeholder.
    pub const EMPTY: Self = FamilySet(SmallVec::new_const());

    /// Test whether the set is empty
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// If the set has a single entry, return it
    ///
    /// This is a common case, and it may be desirable to serialize it specially.
    ///
    /// Returns `None` when multiple entries are contained.
    pub fn get_single(&self) -> Option<&FamilyName> {
        (self.0.len() == 1).then_some(self.0.get(0)).flatten()
    }

    /// Create a selector directly for a supported single generic family.
    ///
    /// Select generic families may be converted into a [`FamilySelector`]
    /// directly. For other cases use [`Self::resolve_as_selector`].
    pub fn try_as_selector(&self) -> Option<FamilySelector> {
        if let [FamilyName::Generic(generic)] = self.0.as_slice() {
            FamilySelector::try_from_generic(*generic)
        } else {
            None
        }
    }

    /// Create a selector, using the supplied resolver when necessary.
    pub fn resolve_as_selector(&self, resolver: &mut Resolver) -> FamilySelector {
        self.try_as_selector()
            .unwrap_or_else(|| resolver.select_families(self.clone()))
    }
}

impl From<FamilyName> for FamilySet {
    fn from(family: FamilyName) -> Self {
        FamilySet(SmallVec::from_buf([family]))
    }
}

impl From<GenericFamily> for FamilySet {
    fn from(family: GenericFamily) -> Self {
        FamilySet(SmallVec::from_buf([family.into()]))
    }
}

impl FromIterator<FamilyName> for FamilySet {
    fn from_iter<I: IntoIterator<Item = FamilyName>>(iter: I) -> Self {
        FamilySet(iter.into_iter().collect())
    }
}

impl std::ops::Deref for FamilySet {
    type Target = [FamilyName];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl IntoIterator for FamilySet {
    type Item = FamilyName;
    type IntoIter = smallvec::IntoIter<[FamilyName; 1]>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// A (cached) family selector
///
/// Select generic family variants are represented directly. Other font family
/// sets are represented through a cached set in [`Resolver`]; construct
/// instances through [`Resolver::select_families`].
///
/// While with feature `serde` this type does support serialization, it is
/// limited to support for a single generic font family. It is thus recommended
/// to resolve a [`FamilySet`] and serialize that instead.
///
/// This is a small, `Copy` type (a newtype over `u64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FamilySelector(u64);

impl FamilySelector {
    /// Glyphs have finishing strokes, flared or tapering ends, or have actual serifed endings.
    pub const SERIF: FamilySelector = FamilySelector(0);

    /// Glyphs have stroke endings that are plain.
    pub const SANS_SERIF: FamilySelector = FamilySelector(1);

    /// All glyphs have the same fixed width.
    pub const MONOSPACE: FamilySelector = FamilySelector(2);

    /// Glyphs in cursive fonts generally have either joining strokes or other cursive characteristics beyond those of italic typefaces. The glyphs are partially or completely connected, and the result looks more like handwritten pen or brush writing than printed letter work.
    pub const CURSIVE: FamilySelector = FamilySelector(3);

    /// Glyphs are taken from the default user interface font on a given platform.
    pub const SYSTEM_UI: FamilySelector = FamilySelector(5);

    /// Fonts that are specifically designed to render emoji.
    pub const EMOJI: FamilySelector = FamilySelector(10);

    /// This is for the particular stylistic concerns of representing mathematics: superscript and subscript, brackets that cross several lines, nesting expressions, and double struck glyphs with distinct meanings.
    pub const MATH: FamilySelector = FamilySelector(11);

    /// A particular style of Chinese characters that are between serif-style Song and cursive-style Kai forms. This style is often used for government documents.
    pub const FANG_SONG: FamilySelector = FamilySelector(12);

    /// Convert a generic family to a selector, if supported directly.
    pub fn try_from_generic(generic: GenericFamily) -> Option<Self> {
        Some(match generic {
            GenericFamily::Serif => Self::SERIF,
            GenericFamily::SansSerif => Self::SANS_SERIF,
            GenericFamily::Monospace => Self::MONOSPACE,
            GenericFamily::Cursive => Self::CURSIVE,
            GenericFamily::SystemUi => Self::SYSTEM_UI,
            GenericFamily::Emoji => Self::EMOJI,
            GenericFamily::Math => Self::MATH,
            GenericFamily::FangSong => Self::FANG_SONG,
            _ => return None,
        })
    }

    /// Convert to a [`GenericFamily`] where possible
    pub fn as_generic(self) -> Option<GenericFamily> {
        match self.0 {
            0 => Some(GenericFamily::Serif),
            1 => Some(GenericFamily::SansSerif),
            2 => Some(GenericFamily::Monospace),
            3 => Some(GenericFamily::Cursive),
            5 => Some(GenericFamily::SystemUi),
            10 => Some(GenericFamily::Emoji),
            11 => Some(GenericFamily::Math),
            12 => Some(GenericFamily::FangSong),
            _ => None,
        }
    }

    /// Get a CSS-style generic family name where possible
    pub fn generic_name(self) -> Option<&'static str> {
        Some(match self.as_generic()? {
            GenericFamily::Serif => "serif",
            GenericFamily::SansSerif => "sans-serif",
            GenericFamily::Monospace => "monospace",
            GenericFamily::Cursive => "cursive",
            GenericFamily::SystemUi => "system-ui",
            GenericFamily::Emoji => "emoji",
            GenericFamily::Math => "math",
            GenericFamily::FangSong => "fangsong",
            _ => return None,
        })
    }

    /// Parse a CSS-style family descriptor
    ///
    /// Supports the generic names of each generic variant named here (e.g.
    /// `serif` for [`Self::SERIF`]); parsing trims whitespace and is case
    /// insensitive.
    pub fn parse_generic(name: &str) -> Option<Self> {
        GenericFamily::parse(name).and_then(Self::try_from_generic)
    }
}

/// Default-constructs to [`FamilySelector::SYSTEM_UI`].
impl Default for FamilySelector {
    fn default() -> Self {
        FamilySelector::SYSTEM_UI
    }
}

/// A font face selection tool
///
/// This tool selects a font according to the given criteria from available
/// system fonts. Selection criteria are based on CSS.
///
/// This can be converted [from](From) a [`FamilySelector`], selecting the
/// default styles.
///
/// While with feature `serde` this type does support serialization, it is
/// limited to support for a single generic font family. It is thus recommended
/// to resolve a [`FamilySet`] and serialize that instead.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct FontSelector {
    /// Family selector
    pub family: FamilySelector,
    /// Weight
    pub weight: FontWeight,
    /// Width
    pub width: FontWidth,
    /// Italic / oblique style
    pub style: FontStyle,
}

impl FontSelector {
    /// Hard-coded emoji font selector
    pub const EMOJI: Self = FontSelector {
        family: FamilySelector::EMOJI,
        weight: FontWeight::NORMAL,
        width: FontWidth::NORMAL,
        style: FontStyle::Normal,
    };

    /// Synonym for default
    ///
    /// Without further parametrization, this will select a generic sans-serif
    /// font which should be suitable for most uses.
    #[inline]
    pub fn new() -> Self {
        FontSelector::default()
    }

    /// Resolve font faces for each matching font
    ///
    /// All font faces matching steps 1-4 will be returned through the `add_face` closure.
    pub(crate) fn select<F>(&self, resolver: &mut Resolver, script: Script, add_face: F)
    where
        F: FnMut(&QueryFont) -> QueryStatus,
    {
        let mut query = resolver.collection.query(&mut resolver.cache);
        if let Some(gf) = self.family.as_generic() {
            debug!(
                "select: Script::{:?}, GenericFamily::{:?}, {:?}, {:?}, {:?}",
                script, gf, self.weight, self.width, self.style
            );

            query.set_families([gf]);
        } else if let Some(set) = resolver.families.get(&self.family) {
            debug!(
                "select: Script::{:?}, {:?}, {:?}, {:?}, {:?}",
                script, set, self.weight, self.width, self.style
            );

            query.set_families(set.0.0.iter());
        }

        query.set_attributes(Attributes {
            width: self.width.into(),
            style: self.style.into(),
            weight: self.weight.into(),
        });

        query.set_fallbacks(script);

        query.matches_with(add_face);
    }

    /// Format CSS-style
    ///
    /// This is similar to the CSS `font` property, though it does not support
    /// size or variant or using relative or global values. Examples:
    ///
    /// - `system-ui`
    /// - `italic bold expanded sans-serif`
    /// - `oblique 10deg 500 175% monospace`
    /// - `300 cursive`
    ///
    /// Weight, width and style will be omitted if normal. Family is required
    /// and must be a single generic name.
    ///
    /// Will return `None` if [`Self::family`] is not one of the generic
    /// families supported by [`FamilySelector`].
    pub fn format_css(&self) -> Option<String> {
        let family = self.family.generic_name()?;
        let mut s = String::new();
        if self.style != FontStyle::Normal {
            s.push_str(&format!("{} ", self.style));
        }
        if self.weight != FontWeight::NORMAL {
            s.push_str(&format!("{} ", self.weight));
        }
        if self.width != FontWidth::NORMAL {
            s.push_str(&format!("{} ", self.width));
        }
        s.push_str(family);
        Some(s)
    }

    /// Parse a CSS-style selector
    ///
    /// Format support is similar to [`Self::format_css`]:
    ///
    /// -   An optional style (see [`FontStyle::parse`])
    /// -   An optional weight (
    ///
    /// Does not (yet) support non-generic font families.
    pub fn parse_css(s: &str) -> Result<Self, &'static str> {
        let mut weight = None;
        let mut width = None;
        let mut style = None;
        let mut last_is_oblique = false;
        let mut family = None;

        for part in s.split_ascii_whitespace() {
            if family.is_some() {
                // We don't (currently) support non-generic or multiple families
                return Err("extra content after family");
            }

            if last_is_oblique {
                last_is_oblique = false;
                // Special case: oblique may be followed by a numeric specifier in degrees
                if part.ends_with("deg") {
                    style = Some(
                        FontStyle::parse(&format!("oblique {part}"))
                            .ok_or("failed to parse oblique angle")?,
                    );

                    continue;
                }
            }

            if style.is_none()
                && let Some(v) = FontStyle::parse(part)
            {
                if v == FontStyle::Oblique(None) {
                    last_is_oblique = true;
                }
                style = Some(v);
            } else if weight.is_none()
                && let Some(v) = FontWeight::parse(part)
            {
                weight = Some(v);
            } else if width.is_none()
                && let Some(v) = FontWidth::parse(part)
            {
                width = Some(v);
            } else {
                family = FamilySelector::parse_generic(part);
                if family.is_none() {
                    return Err("not a supported generic family");
                }
            }
        }

        let Some(family) = family else {
            return Err("missing family name");
        };

        Ok(FontSelector {
            family,
            weight: weight.unwrap_or(FontWeight::NORMAL),
            width: width.unwrap_or(FontWidth::NORMAL),
            style: style.unwrap_or(FontStyle::Normal),
        })
    }
}

impl From<FamilySelector> for FontSelector {
    #[inline]
    fn from(family: FamilySelector) -> Self {
        FontSelector {
            family,
            ..Default::default()
        }
    }
}

#[cfg(feature = "serde")]
mod serde_impls {
    use super::*;
    use serde::{de, ser};
    use std::fmt;

    fn family_name(name: String) -> FamilyName {
        match GenericFamily::parse(&name) {
            Some(generic) => FamilyName::Generic(generic),
            None => FamilyName::Named(name),
        }
    }

    impl ser::Serialize for FamilyName {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            match self {
                FamilyName::Named(name) => ser.serialize_str(name),
                FamilyName::Generic(generic) => ser.collect_str(generic),
            }
        }
    }

    impl<'de> de::Deserialize<'de> for FamilyName {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
            let name = <String as de::Deserialize>::deserialize(de)?;
            Ok(family_name(name))
        }
    }

    impl ser::Serialize for FamilySet {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            match self.0.as_slice() {
                [family] => ser::Serialize::serialize(family, ser),
                families => ser::Serialize::serialize(families, ser),
            }
        }
    }

    impl<'de> de::Deserialize<'de> for FamilySet {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FamilySet;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a family name or an array of family names")
                }

                fn visit_str<E: de::Error>(self, name: &str) -> Result<FamilySet, E> {
                    Ok(FamilySet::from(family_name(name.to_owned())))
                }

                fn visit_seq<A: de::SeqAccess<'de>>(
                    self,
                    mut seq: A,
                ) -> Result<FamilySet, A::Error> {
                    let mut families = SmallVec::new();
                    while let Some(family) = seq.next_element()? {
                        families.push(family);
                    }
                    Ok(FamilySet(families))
                }
            }

            de.deserialize_any(Visitor)
        }
    }

    impl ser::Serialize for FamilySelector {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            if let Some(name) = self.generic_name() {
                ser.serialize_str(name)
            } else {
                Err(ser::Error::custom(
                    "unable to serialize non-generic family selectors",
                ))
            }
        }
    }

    impl<'de> de::Deserialize<'de> for FamilySelector {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FamilySelector, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FamilySelector;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a generic family name")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FamilySelector, E> {
                    FamilySelector::parse_generic(s)
                        .ok_or_else(|| de::Error::invalid_value(de::Unexpected::Str(s), &self))
                }
            }

            de.deserialize_str(Visitor)
        }
    }

    impl ser::Serialize for FontSelector {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            if let Some(s) = self.format_css() {
                ser.serialize_str(&s)
            } else {
                Err(ser::Error::custom(
                    "unable to serialize non-generic family selectors",
                ))
            }
        }
    }

    impl<'de> de::Deserialize<'de> for FontSelector {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FontSelector, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FontSelector;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a CSS-style font selector")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FontSelector, E> {
                    FontSelector::parse_css(s).map_err(de::Error::custom)
                }
            }

            de.deserialize_str(Visitor)
        }
    }
}
