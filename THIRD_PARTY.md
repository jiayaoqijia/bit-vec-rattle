# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bit-vec`

Copyright (c) 2023 The Rust Project Developers, as its license file says, under the [MIT](licenses/bit-vec/LICENSE-MIT)
or [Apache-2.0](licenses/bit-vec/LICENSE-APACHE) license, as you choose. Its source is at
[contain-rs/bit-vec](https://github.com/contain-rs/bit-vec).

| Files | Follow |
|:--|:--|
| `bit_vec/src/lib.rt`, `iter.rt`, `filling.rt`, `traits.rt` | The interface of version 0.10.2, in its `src/lib.rs`: the names, the signatures, what each method does, some messages of panics, and what `Debug` prints |
| `bit_vec/src/words.rt` | Its layout of the bits in words. The loops are new |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## fixedbitset-rattle

[fixedbitset-rattle](https://github.com/jiayaoqijia/fixedbitset-rattle/tree/59e74573a99f2abd4d2cdb14620dd74f137413c6)
is a set of numbers kept as bits, by the same author and under the same license. These files began as copies of files in
its commit `59e74573a99f2abd4d2cdb14620dd74f137413c6`, and were changed from words of 64 bits to words of 32:

| Files | Come from |
|:--|:--|
| `bit_vec/specs/Words.antt` | `fixedbitset/specs/Words.antt` |
| `bit_vec/specs/Lemmas/Bits.antt`, `Order.antt` | `fixedbitset/lemmas/Bits.antt`, `Order.antt` |
| `bit_vec/proofs/Words.antt`, and parts of `Loops.antt`, `Vectors.antt`, `Filling.antt` and `Traits.antt` | The files of these names in `fixedbitset/proofs`, and `Sets.antt` |
| Parts of `bit_vec/src/words.rt`, `traits.rt` and `filling.rt` | The files that do the same in `fixedbitset/src` |
| Parts of `tests` and `bench` | `tests` and `bench` |

## The random numbers of the tests

`tests/oracle/src/main.rs` and `bench/src/times.rs` have the xorshift generator with the shifts 13, 7 and 17, by George
Marsaglia.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
