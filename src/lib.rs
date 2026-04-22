//! # const-int
//!
//! Zero-cost abstraction over integers that may be known at compile time or at runtime.
//!
//! This crate provides the [`MaybeConst<Int>`] trait, implemented both by integer types such as
//! `usize`/`i32`/etc. and their constant counterparts: [`ConstUsize<N>`]/[`ConstI32<N>`]/etc.
//!
//! It gives the benefit of having better-optimized code when a parameter has a constant value,
//! while still supporting dynamic values.
//!
//! Libraries exposing `MaybeConst` in their API should re-export `const_int` so that users don't
//! need to add this crate as a dependency to use it.
//!
//! ## Example
//!
//! ```rust
//! use const_int::MaybeConst;
//!
//! struct MyCollection<C: MaybeConst<usize>> {
//!     capacity: C,
//!     /* .. */
//! }
//!
//! impl<C: MaybeConst<usize>> MyCollection<C> {
//!     fn with_capacity(capacity: C) -> Self {
//!         Self {
//!             capacity,
//!             /* .. */
//!         }
//!     }
//!
//!     fn capacity(&self) -> usize {
//!         self.capacity.get()
//!     }
//! }
//!
//! impl MyCollection<usize> {
//!     fn new() -> Self {
//!         Self::with_capacity(0)
//!     }
//! }
//!
//! let my_collection = MyCollection::with_capacity(const_int::new!(42));
//! assert_eq!(my_collection.capacity(), 42);
//! ```
#![no_std]
use core::fmt::{Debug, Display};

/// Abstraction over an integer that is either a compile-time constant or a runtime variable.
///
/// # Safety
///
/// [`get`](Self::get) must always return the same value for a given instance.
pub unsafe trait MaybeConst<T>: Copy + Debug + Display {
    /// Returns the runtime value.
    fn get(self) -> T;
}

macro_rules! const_int {
    ($($int:ty | $const:ident | $ext: ident),* $(,)?) => {$(
        unsafe impl MaybeConst<$int> for $int {
            fn get(self) -> $int {
                self
            }
        }
        #[doc = concat!("Constant counterpart of `", stringify!($int), "`.")]
        #[derive(Debug, Default, Clone, Copy)]
        pub struct $const<const N: $int>;
        impl<const N: $int> core::fmt::Display for $const<N> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(&N, f)
            }
        }
        unsafe impl<const N: $int> MaybeConst<$int> for $const<N> {
            #[inline(always)]
            fn get(self) -> $int {
                N
            }
        }
        impl crate::exts::$ext for $int {
            type Const<const N: $int> = $const<N>;
            #[inline(always)]
            fn const_new<const N: $int>() -> Self::Const<N> {
                $const::<N>
            }
        }
    )*};
}

const_int!(
    i8 | ConstI8 | I8Ext,
    i16 | ConstI16 | I16Ext,
    i32 | ConstI32 | I32Ext,
    i64 | ConstI64 | I64Ext,
    i128 | ConstI128 | I128Ext,
    isize | ConstIsize | IsizeExt,
    u8 | ConstU8 | U8Ext,
    u16 | ConstU16 | U16Ext,
    u32 | ConstU32 | U32Ext,
    u64 | ConstU64 | U64Ext,
    u128 | ConstU128 | U128Ext,
    usize | ConstUsize | UsizeExt,
    bool | ConstBool | BoolExt,
);

macro_rules! const_ext {
    ($($int:ty | $ext: ident),* $(,)?) => {$(
        #[doc = concat!("Extension of `", stringify!($int), "` providing")]
        /// [`const_new`](Self::const_new).
        ///
        /// `const_new` is used in the [`new!`](crate::new) macro.
        pub trait $ext {
            #[doc = concat!("Constant counterpart of `", stringify!($int), "`.")]
            type Const<const N: $int>: crate::MaybeConst<$int>;
            #[doc = concat!("Returns a constant `", stringify!($int), "`.")]
            fn const_new<const N: $int>() -> Self::Const<N>;
        }
    )*};
}

/// Extension traits for integer types that power [`const_int::new!`](new!).
pub mod exts {
    const_ext!(
        i8 | I8Ext,
        i16 | I16Ext,
        i32 | I32Ext,
        i64 | I64Ext,
        i128 | I128Ext,
        isize | IsizeExt,
        u8 | U8Ext,
        u16 | U16Ext,
        u32 | U32Ext,
        u64 | U64Ext,
        u128 | U128Ext,
        usize | UsizeExt,
        bool | BoolExt,
    );
}

/// Constructs a constant value.
///
/// `new!` returns the appropriate `Const*` wrapper type for the given integer type and literal.
/// It also provides an opinionated shortcut for `usize`.
///
/// # Example
///
/// ```rust
/// use const_int::ConstUsize;
///
/// let capacity: ConstUsize<_> = const_int::new!(usize<42>);
/// // Shortcut for usize
/// let capacity: ConstUsize<_> = const_int::new!(42);
/// ```
#[macro_export]
macro_rules! new {
    (false) => {
        $crate::new!(bool<false>)
    };
    (true) => {
        $crate::new!(bool<true>)
    };
    ($n:literal) => {
        $crate::new!(usize<$n>)
    };
    ($int:ident $(::)? <$n:literal>) => {{
        use $crate::exts::*;
        <$int>::const_new::<$n>()
    }};
}

#[cfg(test)]
mod tests {
    use core::fmt::Debug;

    use crate::{self as const_int, ConstIsize, MaybeConst, exts::I32Ext};

    fn check<T: Eq + Debug>(c: impl MaybeConst<T>, expected: T) {
        assert_eq!(c.get(), expected);
    }

    #[test]
    fn it_works() {
        check(42, 42);
        check(ConstIsize::<42>, 42);
        check(i32::const_new::<42>(), 42);
        check(const_int::new!(u8<42>), 42);
        check(const_int::new!(false), false);
        check(const_int::new!(true), true);
        check(const_int::new!(42), 42usize);
    }
}
