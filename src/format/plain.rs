// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! Implementations for plain text

use super::FormattableText;
use crate::FontToken;
use crate::fonts::{FontSelector, Size};

impl FormattableText for str {
    type Effect = ();

    #[inline]
    fn as_str(&self) -> &str {
        self
    }

    #[inline]
    fn font_tokens(&self, size: Size, font: FontSelector) -> impl Iterator<Item = FontToken> {
        let start = 0;
        std::iter::once(FontToken { start, size, font })
    }

    #[inline]
    fn effect_tokens(&self) -> &[(u32, ())] {
        &[]
    }
}

impl FormattableText for String {
    type Effect = ();

    #[inline]
    fn as_str(&self) -> &str {
        self
    }

    #[inline]
    fn font_tokens(&self, size: Size, font: FontSelector) -> impl Iterator<Item = FontToken> {
        let start = 0;
        std::iter::once(FontToken { start, size, font })
    }

    #[inline]
    fn effect_tokens(&self) -> &[(u32, ())] {
        &[]
    }
}
