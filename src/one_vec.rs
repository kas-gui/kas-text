// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! OneVec

/// A `Vec<T>` optimised for single-element storage
#[derive(Clone, Debug)]
pub enum OneVec<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> Default for OneVec<T> {
    fn default() -> Self {
        Self::Many(vec![])
    }
}

impl<T> From<Vec<T>> for OneVec<T> {
    fn from(mut glyphs: Vec<T>) -> Self {
        if glyphs.len() == 1 {
            OneVec::One(glyphs.remove(0))
        } else {
            OneVec::Many(glyphs)
        }
    }
}

impl<T> OneVec<T> {
    pub fn iter(&self) -> OneVecIter<'_, T> {
        match self {
            Self::One(g) => OneVecIter::One(&g),
            Self::Many(v) => OneVecIter::Many(&v[..]),
        }
    }
}

pub enum OneVecIter<'a, T> {
    One(&'a T),
    Many(&'a [T]),
}

impl<'a, T> Iterator for OneVecIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let next;
        match self {
            OneVecIter::One(g) => {
                next = *g;
                *self = OneVecIter::Many(&[]);
            }
            OneVecIter::Many(s) => {
                if let Some(g) = s.get(0) {
                    next = g;
                    *self = OneVecIter::Many(&s[1..]);
                } else {
                    return None;
                }
            }
        }
        Some(next)
    }
}
