#[cfg(feature = "std")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;
#[cfg(feature = "std")]
use std::prelude::v1::*;

use crate::bitline::base::Bitline;
use core::option::{
    Option,
    Option::{None, Some},
};

/// A 1-bit [`Bitline`] backed by [`bool`].
pub type Bitline1 = bool;

impl Bitline for bool {
    #[inline]
    fn as_empty() -> Self {
        false
    }

    #[inline]
    fn as_full() -> Self {
        true
    }

    #[inline(always)]
    fn mask_01() -> Self {
        false
    }

    #[inline(always)]
    fn mask_10() -> Self {
        true
    }

    #[inline]
    fn by_range(begin: usize, end: usize) -> Self {
        assert!(begin <= end, "inverted range: begin must be <= end");
        assert!(end <= 1, "end index out of range");
        begin == 0 && end == 1
    }

    #[inline]
    fn is_empty(&self) -> bool {
        !*self
    }

    #[inline]
    fn is_full(&self) -> bool {
        *self
    }

    #[inline]
    fn first_index(&self) -> Option<usize> {
        if *self { Some(0) } else { None }
    }

    #[inline]
    fn last_index(&self) -> Option<usize> {
        if *self { Some(0) } else { None }
    }

    #[inline]
    fn radius(&self, n: usize) -> Self {
        if n == 0 { *self } else { false }
    }

    #[inline]
    fn around(&self, _n: usize) -> Self {
        false
    }

    #[inline]
    fn with_around(&self, _n: usize) -> Self {
        *self
    }

    #[inline]
    fn first_bit(&self) -> Self {
        *self
    }

    #[inline]
    fn last_bit(&self) -> Self {
        *self
    }

    #[inline]
    fn first_bits(&self) -> Self {
        *self
    }

    #[inline]
    fn last_bits(&self) -> Self {
        *self
    }

    #[inline]
    fn filled_first_bit_to_last_bit(&self) -> Self {
        *self
    }

    #[inline]
    fn bytes_length() -> usize {
        core::mem::size_of::<bool>()
    }

    #[inline]
    fn length() -> usize {
        1
    }

    #[inline]
    fn num_bits(&self) -> usize {
        usize::from(*self)
    }

    #[inline]
    fn includes(&self, other: Self) -> bool {
        !other || *self
    }

    #[inline]
    fn overlaps(&self, other: Self) -> bool {
        *self && other
    }

    #[inline]
    fn range(&self, begin: usize, end: usize) -> Self {
        *self && Self::by_range(begin, end)
    }

    #[inline]
    fn remove(&self, other: Self) -> Self {
        *self && !other
    }

    #[cfg(feature = "std")]
    #[inline]
    fn bit_repr(&self) -> String {
        if *self {
            String::from("1")
        } else {
            String::from("0")
        }
    }

    #[inline]
    fn left_rotate(&self, _n: usize) -> Self {
        *self
    }

    #[inline]
    fn right_rotate(&self, _n: usize) -> Self {
        *self
    }

    #[inline]
    fn bin_to_gray_code(&self) -> Self {
        *self
    }

    #[inline]
    fn gray_code_to_bin(&self) -> Self {
        *self
    }

    #[inline]
    fn bin_to_bit_reversal_permutation(&self) -> Self {
        *self
    }

    #[inline]
    fn bit_reversal_permutation_to_bin(&self) -> Self {
        *self
    }

    #[inline]
    fn two_bits_gray_code_rotation(&self) -> Self {
        false
    }

    #[inline]
    fn access(&self, index: usize) -> bool {
        assert!(index < 1, "bit index out of range");
        *self
    }

    #[inline]
    fn rank_0(&self, index: usize) -> usize {
        assert!(index <= 1, "bit index out of range");
        if index == 1 && !*self { 1 } else { 0 }
    }

    #[inline]
    fn rank_1(&self, index: usize) -> usize {
        assert!(index <= 1, "bit index out of range");
        if index == 1 && *self { 1 } else { 0 }
    }

    #[inline]
    fn rank_range_0(&self, begin: usize, end: usize) -> usize {
        assert!(begin <= end, "inverted range: begin must be <= end");
        assert!(end <= 1, "end index out of range");
        if begin == 0 && end == 1 && !*self {
            1
        } else {
            0
        }
    }

    #[inline]
    fn rank_range_1(&self, begin: usize, end: usize) -> usize {
        assert!(begin <= end, "inverted range: begin must be <= end");
        assert!(end <= 1, "end index out of range");
        if begin == 0 && end == 1 && *self {
            1
        } else {
            0
        }
    }

    #[inline]
    fn select_0(&self, nth: usize) -> Option<usize> {
        if nth == 0 && !*self { Some(0) } else { None }
    }

    #[inline]
    fn select_1(&self, nth: usize) -> Option<usize> {
        if nth == 0 && *self { Some(0) } else { None }
    }

    #[inline]
    fn select(&self, nth: usize, bit: bool) -> Option<usize> {
        if bit {
            self.select_1(nth)
        } else {
            self.select_0(nth)
        }
    }
}
