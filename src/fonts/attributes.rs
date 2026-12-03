// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0
//
// This file is copied from https://github.com/linebender/parley PR #359.
// Copyright 2024 the Parley Authors

//! Properties for specifying font weight, width and style.

use core::fmt;
use easy_cast::Cast;
use std::{ops::Mul, str::FromStr};

/// Visual width of a font-- a relative change from the normal aspect
/// ratio, typically in the 50% - 200% range.
///
/// The default value is [`FontWidth::NORMAL`].
///
/// In variable fonts, this can be controlled with the `wdth` axis.
///
/// In Open Type, the `u16` [`usWidthClass`] field has 9 values, from 1-9,
/// which doesn't allow for the wide range of values possible with variable
/// fonts.
///
/// See <https://fonts.google.com/knowledge/glossary/width>
///
/// In CSS, this corresponds to the [`font-width`] property, formerly known as
/// [`font-stretch`].
///
/// [`usWidthClass`]: https://learn.microsoft.com/en-us/typography/opentype/spec/os2#uswidthclass
/// [`font-width`]: https://www.w3.org/TR/css-fonts-4/#font-width-prop
/// [`font-stretch`]: https://www.w3.org/TR/css-fonts-4/#font-stretch-prop
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct FontWidth(u16);

impl FontWidth {
    /// Width that is 50% of normal.
    pub const ULTRA_CONDENSED: Self = Self(128);

    /// Width that is 62.5% of normal.
    pub const EXTRA_CONDENSED: Self = Self(160);

    /// Width that is 75% of normal.
    pub const CONDENSED: Self = Self(192);

    /// Width that is 87.5% of normal.
    pub const SEMI_CONDENSED: Self = Self(224);

    /// Width that is 100% of normal. This is the default value.
    pub const NORMAL: Self = Self(256);

    /// Width that is 112.5% of normal.
    pub const SEMI_EXPANDED: Self = Self(288);

    /// Width that is 125% of normal.
    pub const EXPANDED: Self = Self(320);

    /// Width that is 150% of normal.
    pub const EXTRA_EXPANDED: Self = Self(384);

    /// Width that is 200% of normal.
    pub const ULTRA_EXPANDED: Self = Self(512);
}

impl FontWidth {
    /// Creates a new width attribute with the given ratio.
    ///
    /// Panics if the ratio is not between `0` and `255.996`.
    ///
    /// This can also be created [from a percentage](Self::from_percentage).
    ///
    /// # Example
    ///
    /// ```
    /// # use kas_text::fonts::FontWidth;
    /// assert_eq!(FontWidth::from_ratio(1.5), FontWidth::EXTRA_EXPANDED);
    /// ```
    pub fn from_ratio(ratio: f32) -> Self {
        let value = (ratio * 256.0).round();
        assert!(0.0 <= value && value <= (u16::MAX as f32));
        Self(value as u16)
    }

    /// Creates a width attribute from a percentage.
    ///
    /// Panics if the percentage is not between `0%` and `25599.6%`.
    ///
    /// This can also be created [from a ratio](Self::from_ratio).
    ///
    /// # Example
    ///
    /// ```
    /// # use kas_text::fonts::FontWidth;
    /// assert_eq!(FontWidth::from_percentage(87.5), FontWidth::SEMI_CONDENSED);
    /// ```
    pub fn from_percentage(percentage: f32) -> Self {
        Self::from_ratio(percentage / 100.0)
    }

    /// Returns the width attribute as a ratio.
    ///
    /// This is a linear scaling factor with `1.0` being "normal" width.
    ///
    /// # Example
    ///
    /// ```
    /// # use kas_text::fonts::FontWidth;
    /// assert_eq!(FontWidth::NORMAL.ratio(), 1.0);
    /// ```
    pub fn ratio(self) -> f32 {
        (self.0 as f32) / 256.0
    }

    /// Returns the width attribute as a percentage value.
    ///
    /// This is generally the value associated with the `wdth` axis.
    pub fn percentage(self) -> f32 {
        self.ratio() * 100.0
    }

    /// Returns `true` if the width is [normal].
    ///
    /// [normal]: FontWidth::NORMAL
    pub fn is_normal(self) -> bool {
        self == Self::NORMAL
    }

    /// Returns `true` if the width is condensed (less than [normal]).
    ///
    /// [normal]: FontWidth::NORMAL
    pub fn is_condensed(self) -> bool {
        self < Self::NORMAL
    }

    /// Returns `true` if the width is expanded (greater than [normal]).
    ///
    /// [normal]: FontWidth::NORMAL
    pub fn is_expanded(self) -> bool {
        self > Self::NORMAL
    }

    /// Parses the width from a CSS style keyword or a percentage value.
    ///
    /// # Examples
    ///
    /// ```
    /// # use kas_text::fonts::FontWidth;
    /// assert_eq!(FontWidth::parse("semi-condensed"), Some(FontWidth::SEMI_CONDENSED));
    /// assert_eq!(FontWidth::parse("80%"), Some(FontWidth::from_percentage(80.0)));
    /// assert_eq!(FontWidth::parse("wideload"), None);
    /// ```
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        Some(match s {
            "ultra-condensed" => Self::ULTRA_CONDENSED,
            "extra-condensed" => Self::EXTRA_CONDENSED,
            "condensed" => Self::CONDENSED,
            "semi-condensed" => Self::SEMI_CONDENSED,
            "normal" => Self::NORMAL,
            "semi-expanded" => Self::SEMI_EXPANDED,
            "expanded" => Self::EXPANDED,
            "extra-expanded" => Self::EXTRA_EXPANDED,
            "ultra-expanded" => Self::ULTRA_EXPANDED,
            _ => {
                if s.ends_with('%') {
                    let p = s.get(..s.len() - 1)?.parse::<f32>().ok()?;
                    return Some(Self::from_percentage(p));
                }
                return None;
            }
        })
    }
}

impl fmt::Display for FontWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keyword = match *self {
            v if v == Self::ULTRA_CONDENSED => "ultra-condensed",
            v if v == Self::EXTRA_CONDENSED => "extra-condensed",
            v if v == Self::CONDENSED => "condensed",
            v if v == Self::SEMI_CONDENSED => "semi-condensed",
            v if v == Self::NORMAL => "normal",
            v if v == Self::SEMI_EXPANDED => "semi-expanded",
            v if v == Self::EXPANDED => "expanded",
            v if v == Self::EXTRA_EXPANDED => "extra-expanded",
            v if v == Self::ULTRA_EXPANDED => "ultra-expanded",
            _ => {
                return write!(f, "{}%", self.percentage());
            }
        };
        write!(f, "{keyword}")
    }
}

impl Default for FontWidth {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl From<FontWidth> for fontique::FontWidth {
    #[inline]
    fn from(width: FontWidth) -> Self {
        fontique::FontWidth::from_ratio(width.ratio())
    }
}

/// Visual weight class of a font, typically on a scale from 1 to 1000.
///
/// The default value is [`FontWeight::NORMAL`] or `400`.
///
/// In variable fonts, this can be controlled with the `wght` axis. This
/// is a `u16` so that it can represent the same range of values as the
/// `wght` axis.
///
/// See <https://fonts.google.com/knowledge/glossary/weight>
///
/// In CSS, this corresponds to the [`font-weight`] property.
///
/// [`font-weight`]: https://www.w3.org/TR/css-fonts-4/#font-weight-prop
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct FontWeight(u16);

impl FontWeight {
    /// Weight value of 100.
    pub const THIN: Self = Self(100);

    /// Weight value of 200.
    pub const EXTRA_LIGHT: Self = Self(200);

    /// Weight value of 300.
    pub const LIGHT: Self = Self(300);

    /// Weight value of 350.
    pub const SEMI_LIGHT: Self = Self(350);

    /// Weight value of 400. This is the default value.
    pub const NORMAL: Self = Self(400);

    /// Weight value of 500.
    pub const MEDIUM: Self = Self(500);

    /// Weight value of 600.
    pub const SEMI_BOLD: Self = Self(600);

    /// Weight value of 700.
    pub const BOLD: Self = Self(700);

    /// Weight value of 800.
    pub const EXTRA_BOLD: Self = Self(800);

    /// Weight value of 900.
    pub const BLACK: Self = Self(900);

    /// Weight value of 950.
    pub const EXTRA_BLACK: Self = Self(950);
}

impl FontWeight {
    /// Creates a new weight attribute with the given value.
    pub fn new(weight: u16) -> Self {
        Self(weight)
    }

    /// Returns the underlying weight value.
    pub fn value(self) -> u16 {
        self.0
    }

    /// Parses a CSS style font weight attribute.
    ///
    /// This function accepts only `normal`, `bold` and numeric values.
    ///
    /// # Examples
    ///
    /// ```
    /// # use kas_text::fonts::FontWeight;
    /// assert_eq!(FontWeight::parse("normal"), Some(FontWeight::NORMAL));
    /// assert_eq!(FontWeight::parse("bold"), Some(FontWeight::BOLD));
    /// assert_eq!(FontWeight::parse("850"), Some(FontWeight::new(850)));
    /// assert_eq!(FontWeight::parse("invalid"), None);
    /// ```
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        Some(match s {
            "normal" => Self::NORMAL,
            "bold" => Self::BOLD,
            _ => Self(s.parse::<u16>().ok()?),
        })
    }
}

impl Default for FontWeight {
    fn default() -> Self {
        Self::NORMAL
    }
}

impl fmt::Display for FontWeight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keyword = match self.0 {
            400 => "normal",
            700 => "bold",
            _ => return write!(f, "{}", self.0),
        };
        write!(f, "{keyword}")
    }
}

impl From<FontWeight> for fontique::FontWeight {
    #[inline]
    fn from(weight: FontWeight) -> Self {
        fontique::FontWeight::new(weight.value().cast())
    }
}

/// Visual style or 'slope' of a font.
///
/// The default value is [`FontStyle::Normal`].
///
/// In variable fonts, this can be controlled with the `ital`
/// and `slnt` axes for italic and oblique styles, respectively.
/// This uses an `f32` for the `Oblique` variant so so that it
/// can represent the same range of values as the `slnt` axis.
///
/// See <https://fonts.google.com/knowledge/glossary/style>
///
/// In CSS, this corresponds to the [`font-style`] property.
///
/// [`font-style`]: https://www.w3.org/TR/css-fonts-4/#font-style-prop
#[derive(Copy, Clone, PartialEq, Eq, Default, Debug, Hash)]
pub enum FontStyle {
    /// An upright or "roman" style.
    #[default]
    Normal,
    /// Generally a slanted style, originally based on semi-cursive forms.
    /// This often has a different structure from the normal style.
    Italic,
    /// Oblique (or slanted) style with an optional angle in degrees times 256,
    /// counter-clockwise from the vertical.
    ///
    /// To convert `Some(angle)` to degrees, use
    /// `degrees = (angle as f32) / 256.0` or [`FontStyle::oblique_degrees`].
    Oblique(Option<i16>),
}

impl FontStyle {
    /// Parses a font style from a CSS value.
    pub fn parse(mut s: &str) -> Option<Self> {
        s = s.trim();
        Some(match s {
            "normal" => Self::Normal,
            "italic" => Self::Italic,
            "oblique" => Self::Oblique(None),
            _ => {
                if s.starts_with("oblique ") {
                    s = s.get(8..)?;
                    if s.ends_with("deg") {
                        s = s.get(..s.len() - 3)?;
                        if let Ok(degrees) = s.trim().parse::<f32>() {
                            return Some(Self::from_degrees(degrees));
                        }
                    } else if s.ends_with("grad") {
                        s = s.get(..s.len() - 4)?;
                        if let Ok(gradians) = s.trim().parse::<f32>() {
                            return Some(Self::from_degrees(gradians / 400.0 * 360.0));
                        }
                    } else if s.ends_with("rad") {
                        s = s.get(..s.len() - 3)?;
                        if let Ok(radians) = s.trim().parse::<f32>() {
                            return Some(Self::from_degrees(radians.to_degrees()));
                        }
                    } else if s.ends_with("turn") {
                        s = s.get(..s.len() - 4)?;
                        if let Ok(turns) = s.trim().parse::<f32>() {
                            return Some(Self::from_degrees(turns * 360.0));
                        }
                    }
                    return Some(Self::Oblique(None));
                }
                return None;
            }
        })
    }

    /// Convert an `Oblique` payload to an angle in degrees.
    pub const fn oblique_degrees(angle: Option<i16>) -> f32 {
        if let Some(a) = angle {
            (a as f32) / 256.0
        } else {
            14.0
        }
    }

    /// Creates a new oblique style with angle specified in degrees.
    ///
    /// Panics if `degrees` is not between `-90` and `90`.
    pub fn from_degrees(degrees: f32) -> Self {
        assert!(-90.0 <= degrees && degrees <= 90.0);
        let a = (degrees * 256.0).round();
        Self::Oblique(Some(a as i16))
    }
}

impl fmt::Display for FontStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match *self {
            Self::Normal => "normal",
            Self::Italic => "italic",
            Self::Oblique(None) => "oblique",
            Self::Oblique(Some(angle)) => {
                let degrees = (angle as f32) / 256.0;
                return write!(f, "oblique {degrees}deg");
            }
        };
        write!(f, "{value}")
    }
}

impl From<FontStyle> for fontique::FontStyle {
    #[inline]
    fn from(style: FontStyle) -> Self {
        match style {
            FontStyle::Normal => fontique::FontStyle::Normal,
            FontStyle::Italic => fontique::FontStyle::Italic,
            FontStyle::Oblique(None) => fontique::FontStyle::Oblique(None),
            FontStyle::Oblique(slant) => {
                fontique::FontStyle::Oblique(Some(FontStyle::oblique_degrees(slant)))
            }
        }
    }
}

/// Font size (virtual pixels)
///
/// This represents an unscaled font size, or more precisely virtual pixels per
/// Em, where an Em is the body height of the typeface (roughly equivalent to
/// the width of an `M`).
///
/// This type does not implement [`Default`]. `Self::from_px(16.0)` may be used
/// as the "web default" size.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct PxSize(f32);

impl PxSize {
    /// Construct a new `PxSize`
    ///
    /// Units: virtual pixels per Em (i.e. line height in unscaled pixels).
    ///
    /// Note: this is equivalent to the macOS definition of "Point" size.
    pub fn from_px(size: f32) -> Self {
        PxSize(size)
    }

    /// Convert from a "Point" size
    ///
    /// Units are Points-per-Em.
    ///
    /// "Points" are a traditional measure of font size. We use the Desktop
    /// Publishing (DTP) Point standard: 1/72 of an inch. To convert to pixels,
    /// we assume 96 dots-per-inch.
    ///
    /// Warning: this is not equivalent to the macOS "Point". Use
    /// [`Self::from_px`] instead for that.
    pub fn from_pt(pt: f32) -> Self {
        Self(pt * 4.0 / 3.0)
    }

    /// Convert from inches
    pub fn from_in(x: f32) -> Self {
        Self(x * 96.0)
    }

    /// Convert from mm
    pub fn from_mm(x: f32) -> Self {
        Self(x * 96.0 / 25.4)
    }

    /// Get as unscaled pixels
    pub fn as_px(self) -> f32 {
        self.0
    }

    /// Convert to a Point size
    pub fn as_pt(self) -> f32 {
        self.0 * 0.75
    }

    /// Convert to dots-per-Em (aka physical pixels)
    pub fn scale_by(self, scale_factor: f32) -> Size {
        Size(self.0 * scale_factor)
    }
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum ParseSizeError {
    #[error("no suffix found")]
    NoSuffix,
    #[error("invalid suffix")]
    InvalidSuffix,
    #[error(transparent)]
    Parse(#[from] std::num::ParseFloatError),
}

/// Support parsing text
///
/// The following suffixes are supported, case sensitive:
/// -   px: virtual pixels
/// -   pt: Points
/// -   mm: millimeters
/// -   in: inches
impl FromStr for PxSize {
    type Err = ParseSizeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut b = s.len();
        while b > 0 && s.as_bytes()[b - 1].is_ascii_lowercase() {
            b -= 1
        }
        let suffix = &s[b..];
        let n = f32::from_str(&s[..b])?;

        Ok(match suffix {
            "px" => Self::from_px(n),
            "mm" => Self::from_mm(n),
            "in" => Self::from_in(n),
            "pt" => Self::from_pt(n),
            _ => return Err(ParseSizeError::InvalidSuffix),
        })
    }
}

/// Display as a pixel size (e.g. "16px")
impl fmt::Display for PxSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}px", self.0)
    }
}

impl Mul<f32> for PxSize {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        PxSize(self.0 * rhs)
    }
}

/// Font size (relative or virtual pixels)
///
/// The default value is `Relative(1.0)`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum FontSize {
    /// A specified size
    Absolute(PxSize),
    /// A multiplier, relative to some (here unspecified) baseline
    Relative(f32),
}

impl Default for FontSize {
    fn default() -> Self {
        FontSize::Relative(1.0)
    }
}

impl From<PxSize> for FontSize {
    fn from(size: PxSize) -> Self {
        FontSize::Absolute(size)
    }
}

/// Support parsing text
///
/// The following suffixes are supported, case sensitive:
/// -   px: virtual pixels
/// -   pt: Points
/// -   mm: millimeters
/// -   in: inches
/// -   %: relative to some other size, as a percentage
impl FromStr for FontSize {
    type Err = ParseSizeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match PxSize::from_str(s) {
            Ok(size) => Ok(Self::Absolute(size)),
            Err(err) => {
                if s.ends_with("%") {
                    let end = s.len() - 1;
                    let n = f32::from_str(&s[..end])?;
                    Ok(Self::Relative(n / 100.0))
                } else {
                    Err(err)
                }
            }
        }
    }
}

impl fmt::Display for FontSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absolute(size) => size.fmt(f),
            Self::Relative(size) => write!(f, "{}%", size * 100.0),
        }
    }
}

impl FontSize {
    /// Convert to a virtual pixel size, using the given `base` size for relative variants
    pub fn as_px(self, base: PxSize) -> PxSize {
        match self {
            Self::Absolute(size) => size,
            Self::Relative(rel) => base * rel,
        }
    }

    /// Convert to dots-per-Em (aka physical pixels), using the given `base` size
    pub fn scale_by(self, base: PxSize, scale_factor: f32) -> Size {
        self.as_px(base).scale_by(scale_factor)
    }
}

/// Scaled font size aka "dpem"
///
/// Units: dots (i.e. physical pixels) per Em, also known as "dpem".
///
/// This type should not normally be serialized or constructed directly: it is
/// recommended to specify sizes using [`FontSize`] or [`PxSize`] then convert
/// using [`PxSize::scale_by`].
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Size(f32);

impl Size {
    /// Whether this is considered a valid size
    pub fn is_valid(self) -> bool {
        self.0.is_finite() && self.0 > 0.0
    }

    /// Construct from dpem
    ///
    /// It is recommended to scale a [`PxSize`] or [`FontSize`] instead.
    pub fn from_dpem(dpem: f32) -> Self {
        Size(dpem)
    }

    /// Get the raw value (dpem)
    pub fn dpem(self) -> f32 {
        self.0
    }
}

impl Mul<f32> for Size {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Size(self.0 * rhs)
    }
}

#[cfg(feature = "serde")]
mod serde_impls {
    use super::*;
    use serde::{de, ser};

    impl ser::Serialize for FontWidth {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            ser.serialize_str(&self.to_string())
        }
    }

    impl<'de> de::Deserialize<'de> for FontWidth {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FontWidth, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FontWidth;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a keyword or integer percentage")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FontWidth, E> {
                    FontWidth::parse(s)
                        .ok_or_else(|| de::Error::invalid_value(de::Unexpected::Str(s), &self))
                }
            }

            de.deserialize_str(Visitor)
        }
    }

    impl ser::Serialize for FontWeight {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            ser.serialize_str(&self.to_string())
        }
    }

    impl<'de> de::Deserialize<'de> for FontWeight {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FontWeight, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FontWeight;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a keyword or integer")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FontWeight, E> {
                    FontWeight::parse(s)
                        .ok_or_else(|| de::Error::invalid_value(de::Unexpected::Str(s), &self))
                }
            }

            de.deserialize_str(Visitor)
        }
    }

    impl ser::Serialize for FontStyle {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            ser.serialize_str(&self.to_string())
        }
    }

    impl<'de> de::Deserialize<'de> for FontStyle {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FontStyle, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FontStyle;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a keyword or 'oblique' value")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FontStyle, E> {
                    FontStyle::parse(s)
                        .ok_or_else(|| de::Error::invalid_value(de::Unexpected::Str(s), &self))
                }
            }

            de.deserialize_str(Visitor)
        }
    }

    impl ser::Serialize for PxSize {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            ser.serialize_str(&self.to_string())
        }
    }

    impl<'de> de::Deserialize<'de> for PxSize {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<PxSize, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = PxSize;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a font size with suffix px, mm, in or pt")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<PxSize, E> {
                    PxSize::from_str(s).map_err(de::Error::custom)
                }
            }

            de.deserialize_str(Visitor)
        }
    }

    impl ser::Serialize for FontSize {
        fn serialize<S: ser::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
            ser.serialize_str(&self.to_string())
        }
    }

    impl<'de> de::Deserialize<'de> for FontSize {
        fn deserialize<D: de::Deserializer<'de>>(de: D) -> Result<FontSize, D::Error> {
            struct Visitor;
            impl<'de> de::Visitor<'de> for Visitor {
                type Value = FontSize;

                fn expecting(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
                    write!(fmt, "a font size with suffix px, mm, in or pt")
                }

                fn visit_str<E: de::Error>(self, s: &str) -> Result<FontSize, E> {
                    FontSize::from_str(s).map_err(de::Error::custom)
                }
            }

            de.deserialize_str(Visitor)
        }
    }
}
