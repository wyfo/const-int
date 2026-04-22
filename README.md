# const-int

Zero-cost abstraction over integers that may be known at compile time or at runtime.

This crate provides the `MaybeConst<Int>` trait, implemented both by integer types such as
`usize`/`i32`/etc. and their constant counterparts: `ConstUsize<N>`/`ConstI32<N>`/etc.

It gives the benefit of having better-optimized code when a parameter has a constant value,
while still supporting dynamic values.

## Example

```rust
use const_int::MaybeConst;

struct MyCollection<C: MaybeConst<usize>> {
    capacity: C,
    /* .. */
}

impl<C: MaybeConst<usize>> MyCollection<C> {
    fn with_capacity(capacity: C) -> Self {
        Self {
            capacity,
            /* .. */
        }
    }

    fn capacity(&self) -> usize {
        self.capacity.get()
    }
}

impl MyCollection<usize> {
    fn new() -> Self {
        Self::with_capacity(0)
    }
}

let my_collection = MyCollection::with_capacity(const_int::new!(42));
assert_eq!(my_collection.capacity(), 42);
```

## License

Licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT license](LICENSE-MIT)

at your option.
