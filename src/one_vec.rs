// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License in the LICENSE-APACHE file or at:
//     https://www.apache.org/licenses/LICENSE-2.0

//! OneVec

use std::iter::FusedIterator;
use std::mem;
use std::ops::{Deref, DerefMut};

/// A `Vec<T>` optimised for single-element storage
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OneVec<T> {
    One([T; 1]),
    Many(Vec<T>),
}

impl<T> Default for OneVec<T> {
    fn default() -> Self {
        Self::Many(vec![])
    }
}

impl<T> From<T> for OneVec<T> {
    fn from(item: T) -> Self {
        OneVec::One([item])
    }
}

impl<T> From<Vec<T>> for OneVec<T> {
    fn from(mut v: Vec<T>) -> Self {
        if v.len() == 1 {
            OneVec::One([v.remove(0)])
        } else {
            OneVec::Many(v)
        }
    }
}

impl<T> OneVec<T> {
    pub const fn new() -> Self {
        Self::Many(vec![])
    }

    pub fn len(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Many(v) => v.len(),
        }
    }

    pub fn clear(&mut self) {
        let state: Self = mem::take(self);
        *self = match state {
            Self::One([_]) => Self::Many(vec![]),
            Self::Many(mut v) => {
                v.clear();
                Self::Many(v)
            }
        }
    }

    pub fn push(&mut self, item: T) {
        let state: Self = mem::take(self);
        *self = match state {
            Self::Many(v) if v.is_empty() => Self::One([item]),
            Self::One([first]) => Self::Many(vec![first, item]),
            Self::Many(mut v) => {
                v.push(item);
                Self::Many(v)
            }
        }
    }

    pub fn iter(&self) -> Iter<'_, T> {
        match self {
            Self::One([g]) => Iter::One(g),
            Self::Many(v) => Iter::Many(&v[..]),
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        match self {
            Self::One([g]) => IterMut::One(g),
            Self::Many(v) => IterMut::Many(&mut v[..]),
        }
    }
}

impl<T> Deref for OneVec<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        match self {
            OneVec::One(one) => one,
            OneVec::Many(many) => many,
        }
    }
}

impl<T> DerefMut for OneVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match self {
            OneVec::One(one) => one,
            OneVec::Many(many) => many,
        }
    }
}

impl<T> FromIterator<T> for OneVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        if iter.size_hint().0 > 1 {
            return OneVec::Many(iter.collect());
        }
        let Some(first) = iter.next() else {
            return OneVec::new();
        };
        if let Some(second) = iter.next() {
            let mut v = Vec::with_capacity(2 + iter.size_hint().0);
            v.push(first);
            v.push(second);
            v.extend(iter);
            OneVec::Many(v)
        } else {
            OneVec::One([first])
        }
    }
}

impl<T> IntoIterator for OneVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            OneVec::One([item]) => IntoIter::One(item),
            OneVec::Many(v) => IntoIter::Many(v.into_iter()),
        }
    }
}

pub enum IntoIter<T> {
    One(T),
    Many(std::vec::IntoIter<T>),
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let state = mem::replace(self, IntoIter::Many(Default::default()));
        match state {
            IntoIter::One(g) => Some(g),
            IntoIter::Many(mut iter) => {
                let result = iter.next();
                *self = IntoIter::Many(iter);
                result
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            IntoIter::One(_) => (1, Some(1)),
            IntoIter::Many(i) => i.size_hint(),
        }
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}
impl<T> FusedIterator for IntoIter<T> {}

pub enum Iter<'a, T> {
    One(&'a T),
    Many(&'a [T]),
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let state = mem::replace(self, Iter::Many(&[]));
        match state {
            Iter::One(g) => Some(g),
            Iter::Many(mut s) => {
                let result = s.split_off_first();
                *self = Iter::Many(s);
                result
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = match self {
            Iter::One(_) => 1,
            Iter::Many(i) => i.len(),
        };
        (len, Some(len))
    }
}

impl<'a, T> ExactSizeIterator for Iter<'a, T> {}
impl<'a, T> FusedIterator for Iter<'a, T> {}

pub enum IterMut<'a, T> {
    One(&'a mut T),
    Many(&'a mut [T]),
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        let state = mem::replace(self, IterMut::Many(&mut []));
        match state {
            IterMut::One(g) => Some(g),
            IterMut::Many(mut s) => {
                let result = s.split_off_first_mut();
                *self = IterMut::Many(s);
                result
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = match self {
            IterMut::One(_) => 1,
            IterMut::Many(i) => i.len(),
        };
        (len, Some(len))
    }
}

impl<'a, T> ExactSizeIterator for IterMut<'a, T> {}
impl<'a, T> FusedIterator for IterMut<'a, T> {}
