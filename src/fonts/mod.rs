// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! Font selection and loading
//!
//! Fonts are managed by the [`FontLibrary`], of which a static singleton
//! exists and can be accessed via [`library()`].
//!
//! ### Font sizes
//!
//! Font sizes are represented as follows:
//! - [`PxSize`]: a size in virtual pixels (e.g. `16px`); this is
//!   serializable and convertible to and from physical sizes (assumes 96 DPI)
//! - [`FontSize`]: either a [`PxSize`] or a relative size; this is serializable
//! - [`Size`]: a size in physical pixels, aka "dpem" (dots-per-Em)
//! - [`DPU`](crate::DPU): pixels per internal font unit

mod attributes;
mod face;
mod library;
mod resolver;
mod scaled;

pub use attributes::*;
pub use face::Face;
pub use fontique::GenericFamily;
pub use library::{FaceId, FontLibrary, NoFontMatch, library};
pub use read_fonts::types::NameId;
pub use resolver::*;
pub use scaled::ScaledFace;

unsafe fn extend_lifetime<'b, T: ?Sized>(r: &'b T) -> &'static T {
    unsafe { std::mem::transmute::<&'b T, &'static T>(r) }
}
