#![no_std]
use core::fmt::{Debug, Display};

/// # Safety
///
/// `get` must always return the same value.
pub unsafe trait MaybeConst<T>: Copy + Debug + Display {
    const IS_CONST: bool = size_of::<Self>() == 0;
    fn get(self) -> T;
}

/// # Safety
///
/// After `update` call, `into` must return `new`.
pub unsafe trait Dynamic<T>: MaybeConst<T> {
    fn update(&mut self, new: T);
}

macro_rules! const_int {
    ($($int:ty | $const:ident | $ext: ident),* $(,)?) => {$(
        unsafe impl MaybeConst<$int> for $int {
            fn get(self) -> $int {
                self
            }
        }
        unsafe impl Dynamic<$int> for $int {
            #[inline(always)]
            fn update(&mut self, new: $int) {
                *self = new;
            }
        }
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
        pub trait $ext {
            type Const<const N: $int>: MaybeConst<$int>;
            fn const_new<const N: $int>() -> Self::Const<N>;
        }
        impl $ext for $int {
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
        use $crate::*;
        <$int>::const_new::<$n>()
    }};
}

pub use new as c;

#[cfg(test)]
mod tests {
    use core::fmt::Debug;

    use crate::{c, ConstIsize, I32Ext, MaybeConst};

    fn check<T: Eq + Debug>(c: impl MaybeConst<T>, expected: T) {
        assert_eq!(c.get(), expected);
    }

    #[test]
    fn it_works() {
        check(42, 42);
        check(ConstIsize::<42>, 42);
        check(i32::const_new::<42>(), 42);
        check(c!(u8<42>), 42);
        check(c!(false), false);
        check(c!(true), true);
        check(c!(42), 42usize);
    }
}
