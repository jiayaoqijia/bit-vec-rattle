---
name: bit-vec-rattle
description: "Use bit-vec-rattle, a proved `BitVec` for Rattle: a growable list of booleans kept as bits, with push, insert, split, bitwise operations, bytes and iterators. Use when Rattle code (.rt files) needs a long list of flags, a bit mask of any length or the bits of some bytes, when porting Rust code that uses the `bit-vec` crate, or when a proof has to say what such a list holds."
license: GPL-3.0-only
---

# bit-vec-rattle

A `BitVec` is a list of booleans that can grow, 32 to a word. Its contracts are proved, so your own proofs can build on
them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bit-vec-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bit-vec-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bit_vec_rattle")
   local_path_override(module_name = "bit_vec_rattle", path = "../bit-vec-rattle")
   ```

3. Add `"@bit_vec_rattle//bit_vec"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bit_vec::BitVec;

let mut bits = BitVec::from_elem(10, false);      // ten bits, all 0
bits.set(2, true);                                // panics from 10 on
bits.push(true);                                  // now 00100000001
let third = bits.get(2);                          // Some(true), and None past the end
let many = bits.count_ones();                     // 2, as a u64

let mask = BitVec::from_bytes(&[0b1010_0000, 0b0001_0010]);    // 1010000000010010
bits.grow(5, true);                               // five more, all 1
let changed = bits.and(&mask);                    // panics unless both are as long
let bytes = bits.to_bytes();                      // zeros fill up the last byte

let rest = bits.split_off(8);                     // `bits` keeps the first 8
for bit in &rest { }                              // from the first on, and .iter().rev() goes back
```

- **Bytes have their highest bit first**, and words their lowest. So `from_bytes(&[1])` has its only 1 at index 7, and
  `storage()` shows the bit at index 0 as the lowest one.
- **`or`, `and`, `xor`, `difference`, `nand`, `nor` and `xnor` change the first vector.** They return whether a bit
  changed, and panic if the lengths differ. So does `eq_vec`.
- **`clear` sets all bits to 0 and keeps the length**, as in the Rust crate. `remove_all` makes the vector empty.
- **`==` sees the length too.** The bits 10 and the bits 100 are two different vectors.
- **`all()` is true if there is no bit**, and so is `none()`.
- **`insert` and `remove` move all bits behind the place.** At the end, use `push` and `pop`.
- **Missing**: `get_mut`, `iter_mut`, the `unsafe` methods, words of another size than 32 bits, and `serde`.

## Prove with it

A contract sees a vector as a `List Bool`, with the bit at 0 first. The words are in
[`bit_vec/specs/Lib.antt`](../../bit_vec/specs/Lib.antt). To use them, write `pub use Rattle.bit_vec.specs as bits` in
your own `specs/Lib.antt`, and then `specs.bits.has` in a contract.

| Word | Meaning |
|:--|:--|
| `has bits i` | The bit at `i`, and `false` past the end |
| `ones bits`, `zeros bits` | How many are 1, and how many 0 |
| `every bits`, `some bits` | Whether all are 1, and whether any is |
| `joined on_bits xs ys` | Two at a time, where `on_bits` is `or`, `and`, `without`, `xor`, `nand`, `nor` or `xnor` |
| `equal xs ys` | `==`, as a `Bool` |
| `bytes.to_bits bytes`, `bytes.of_bits bits` | What `from_bytes` and `to_bytes` give |
| `words.words_of bits` | What `storage` shows |

| Call | What it ensures |
|:--|:--|
| `push(b)` | `self.new ≡ self.old ++ [ b ]` |
| `set(i, b)` | `self.new ≡ set self.old i b`, and `i < length self.old` |
| `get(i)` | `result ≡ get_elem? self.now i` |
| `insert(at, b)` | `self.new ≡ take at self.old ++ b ∷ drop at self.old` |
| `remove(at)` | `removed`: `result ≡ has self.old at`, and `rest`: `self.new ≡ take at self.old ++ drop (at + 1) self.old` |
| `truncate(n)` | `self.new ≡ take n self.old` |
| `grow(n, b)` | `self.new ≡ self.old ++ replicate n b` |
| `append(&mut other)` | `joins`: `self.new ≡ self.old ++ other.old`, and `empties`: `other.new ≡ []` |
| `split_off(at)` | `front`: `self.new ≡ take at self.old`, and `rest`: `result ≡ drop at self.old` |
| `and(&other)` | `self.new ≡ joined and self.old other.now`, and `changed`: `result ≡ not (equal self.old self.new)` |

These are functions on lists from `native.List` and `std.List`, so their lemmas apply.
`Rattle.bit_vec.specs.Lemmas.Order` has `same_bits`, which goes from `equal xs ys ≡ true` to `xs ≡ ys`, `equal_itself`
for the other direction, and `words_have`, which says what a bit of `storage` is.

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) proves that `split_off` and `append` together rotate a
vector:

```antt
known.end-bits
∙ known.append.ensures.joins
∙ (λ k. known.split_off-turned.ensures.rest k ++ known.split_off-turned.ensures.front k)
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
