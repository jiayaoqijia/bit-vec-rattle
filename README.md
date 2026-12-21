<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bit-vec-rattle</h1>

<p align="center">
  <strong>A growable list of bits, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/contain-rs/bit-vec"><code>bit-vec</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bit--vec%200.10.2-340%2C000%20cases-blue" alt="tested against bit-vec 0.10.2: 340,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/contain-rs/bit-vec"><img src="https://img.shields.io/badge/port%20of-bit--vec-dea584?logo=rust&amp;logoColor=white" alt="port of: bit-vec" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code.
>
> The bits, the results and the panics of every method are proved. What `Debug` prints, how much room there is, and
> that the Rust crate gives the same, are only tested. `get_mut`, `iter_mut`, the `unsafe` methods, words of other
> sizes and `serde` are [missing](#what-is-missing).

A `BitVec` is a list of booleans that can grow, and takes one bit for each. The code works on words of 32 bits, so one
wrong shift or mask can spoil a bit that nobody looked at. Here it is proved for every bit and every length that it is
the right one, and that the unused bits of the last word stay 0.

```rust
use bit_vec::BitVec;

let mut bits = BitVec::from_elem(10, false);
bits.set(2, true);
bits.push(true);
assert!(bits.to_string() == "00100000001");
assert!(bits.get(2) == Some(true) && bits.get(11) == None);
assert!(bits.count_ones() == 2 && !bits.all());

// The highest bit of a byte comes first.
let mask = BitVec::from_bytes(&[0b1010_0000, 0b0001_0010]);
assert!(mask.to_string() == "1010000000010010");

bits.grow(5, true);
let changed = bits.and(&mask);
assert!(changed && bits.to_string() == "0010000000010010");
assert!(bits.to_bytes() == [0b0010_0000, 0b0001_0010]);
```

| Claim | Basis |
|:--|:--|
| Each method leaves and gives exactly the bits that its contract says, for every length, panics only where the contract says so, and nothing reads or writes memory that it shouldn't | **Proved** |
| It gives the same results and keeps the same words as the Rust crate, in 340,000 cases | **Tested** |
| On 65,536 bits it is faster than the crate compiled for the same processor in 15 of 21 tasks, and slower in 6. `insert` with `remove` takes 3.4 times as long | **Measured**, on one machine |

**Related work.** [fixedbitset-rattle](https://github.com/jiayaoqijia/fixedbitset-rattle), by the same author, is a set
of numbers that are kept as bits, and this port reuses some of its definitions and proofs.
[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/bitset), by
another author, has a `BitSet` with loops over vectors of four words. Its contracts say that a change keeps the size of
the set. The ones here also say which bits are set afterwards.

## Features

- **Proved bit by bit**: the code works on words, and the contracts speak of a list of booleans.
- **Exact panics**: a contract names each case in which a method panics, and says that it does in those only.
- **The unused bits are always 0**, which `==`, `all`, `count_ones` and `hash` need to be right.
- **Bytes in both directions**, with the order of the bits in the contract.
- **All seven bitwise operations of the crate**, each with a proved answer to whether a bit changed.
- **The names of the Rust crate**, and no `unsafe`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/bit-vec-rattle.git
cd bit-vec-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/bits.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/bits.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bit_vec_rattle")
local_path_override(module_name = "bit_vec_rattle", path = "../bit-vec-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bit_vec_rattle//bit_vec",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a vector as the
list of its bits, with the one at index 0 first. These two, from [`bit_vec/src/lib.rt`](bit_vec/src/lib.rt), are
typical:

```rust
pub fn insert(&mut self, at: usize, bit: bool)
    ensures { self.new ≡ take at self.old ++ bit ∷ drop at self.old }
    ensures inside { at ≤ length self.old × length self.old + 1 < 2 ^ 64 }
    panics_only_if { length self.old < at ⊎ 2 ^ 64 ≤ length self.old + 1 }

pub fn or(&mut self, other: &BitVec) -> bool
    ensures { self.new ≡ specs.joined specs.or self.old other.now }
    ensures changed { result ≡ not (specs.equal self.old self.new) }
    ensures sizes { length self.old ≡ length other.now }
    panics_only_if { length self.old ≢ length other.now }
```

`++` joins two lists, `∷` puts a bit in front of one, and `⊎` is "or". The second one is in a macro, which writes it for
all seven operations on two vectors. The definitions, such as `joined`, are in
[`bit_vec/specs/Lib.antt`](bit_vec/specs/Lib.antt):

```antt
-- Two bits at a time, up to the end of the shorter list.
joined : (on_bits : Bool → Bool → Bool) → List Bool → List Bool → List Bool
joined _ [] _ = []
joined _ (_ ∷ _) [] = []
joined on_bits (x ∷ xs) (y ∷ ys) = on_bits x y ∷ joined on_bits xs ys
```

```mermaid
flowchart LR
    src["<b>bit_vec/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bit_vec/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bit_vec/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Methods | Promise |
|:--|:--|
| `from_elem`, `from_bytes`, `from_fn`, `collect` | The vector has just these bits. `from_fn` calls the function once for each index, in rising order |
| `get`, `[i]`, `set`, `push`, `pop`, `insert`, `remove` | The result is the right bit, and no other bit changes or moves to a wrong place |
| `truncate`, `grow`, `append`, `split_off`, `extend` | The same for many bits at once. `append` leaves the other vector empty |
| `fill`, `set_all`, `clear`, `negate`, `remove_all` | Every bit is as it should be, and the first four keep the length |
| `or`, `and`, `difference`, `xor`, `nand`, `nor`, `xnor`, `union`, `intersect` | Each bit is what the operation gives for the two old ones, and the result says whether any bit changed |
| `all`, `any`, `none`, `count_ones`, `count_zeros`, `eq_vec` | The answer is that of the list |
| `to_bytes`, `storage`, `blocks` | The bytes and the words have the bits in the order that [`Bytes.antt`](bit_vec/specs/Bytes.antt) and [`Words.antt`](bit_vec/specs/Words.antt) say, with zeros after the last one |
| `iter`, `into_iter`, `for` | They give each bit once, in order and from both ends, and `len` says how many are left |
| `==`, `<`, `cmp`, `hash` | `==` compares the lists. The first bit that differs decides the order, and else the length. The hash is that of the length and then of each word |
| `Display` | A `1` or a `0` for each bit |

These methods panic, and the contract of each names exactly when:

| Methods | Panic if |
|:--|:--|
| `set`, `[i]`, `remove` | the index is the length or more |
| `insert`, `split_off` | the index is more than the length |
| `or` and the other operations on two vectors, `eq_vec` | the lengths differ |
| `push`, `insert`, `grow`, `append`, `reserve`, `reserve_exact`, `from_bytes` | a `usize` can't count the bits |

All other calls return. `extend` and `collect` do too, unless the iterator that you give them doesn't end or panics, or
gives too many bits.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`bit_vec/src`](bit_vec/src), and the definitions in
  [`bit_vec/specs`](bit_vec/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Known faults of the Rust crate

[RustSec](https://rustsec.org) lists no advisory for `bit-vec`, as of December 2026. Two faults of version 0.10.1 were
fixed in 0.10.2: `split_off` could keep a word too many, which made `all` and `count_zeros` wrong
([#167](https://github.com/contain-rs/bit-vec/issues/167)), and `nor` and `xnor` could say that a bit changed when none
had ([#165](https://github.com/contain-rs/bit-vec/issues/165)). Here the
contracts say which bits and words are left, and when the result is `true`, so neither fault fits them. The first kind was
also [planted](#tests), and the build refused it.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 828 | 306 | 3,635 |

That is about 4.4 lines of proof for each line of code. Most of them go from words to bits: that a loop which moves
32 bits in each turn puts each one where the contract says. A reader can skip them, since the build checks them. The
contracts have to be read.

## Design

A vector is a `Vec` of words and a length. Two facts hold between any two calls, and each method has to leave them as
they were: there are just enough words, and the bits past the length are 0. So comparing, counting and joining can work
on whole words, and `push` only has to set a bit.

`append` first fills the last word, and then copies whole ones. Each of these is made of two neighbours:

```mermaid
flowchart LR
    a["<b>first vector</b><br/>40 bits, 8 in the last word"] --> fill["word 1<br/>its 8 bits, and the<br/>first 24 of the other"]
    b["<b>second vector</b><br/>70 bits"] --> fill
    b --> w2["word 2<br/>bits 24 to 55, from<br/>words 0 and 1"]
    b --> w3["word 3<br/>bits 56 to 69, from<br/>words 1 and 2"]
    fill --> done["110 bits in 4 words,<br/>the last 18 of them 0"]
    w2 --> done
    w3 --> done
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class fill,w2,w3 step
    class done good
```

`split_off` uses the same copy. `insert` and `remove` go through the words from their place to the end, and carry one
bit from each to its neighbour. `cmp` skips words that are the same before it looks for the bit that decides.

## API

| Part | Available |
|:--|:--|
| Making one | `new`, `from_elem`, `with_capacity`, `from_bytes`, `from_fn`, `default`, `clone`, `collect` |
| One bit | `get`, `[i]`, `set`, `push`, `push_within_capacity`, `pop`, `insert`, `remove` |
| Length | `len`, `is_empty`, `truncate`, `grow`, `append`, `split_off`, `extend`, `remove_all` |
| Room | `capacity`, `reserve`, `reserve_exact`, `shrink_to_fit` |
| All bits | `fill`, `set_all`, `clear`, `negate`, `all`, `any`, `none`, `count_ones`, `count_zeros` |
| Two vectors | `or`, `and`, `difference`, `xor`, `nand`, `nor`, `xnor`, `union`, `intersect`, `eq_vec`, `==`, `<`, `cmp` |
| Bytes and words | `to_bytes`, `storage`, `blocks` |
| Iterators | `iter`, `into_iter`, `for`, all from both ends and with `len` |
| Other traits | `Hash`, `Display`, `Debug` |

The Rust crate advises against `set_all`, `clear`, `union` and `intersect`, which are `fill(true)`, `fill(false)`, `or`
and `and`. They are here for programs that still call them.

### What is missing

- `get_mut` and `iter_mut`, with the type `MutBorrowedBit`. Use `get` and `set`.
- The `unsafe` methods `get_unchecked`, `get_unchecked_mut`, `storage_mut` and `set_len`.
- Words of 8, 16, 64 bits or the size of a pointer, and the functions whose names end in `_general`.
- `serde`, `borsh` and `miniserde`, and the `DeserializeError` that belongs to them.
- A `no_std` build.

### What is different

- `into_iter().len()` gives the number of bits that are left. In version 0.10.2 of the Rust crate it panics, because
  the `size_hint` of that iterator is missing.
- `append` panics if a `usize` can't count the bits. The Rust crate checks that only in a debug build. No machine has
  the memory for it.
- `extend` and `collect` don't ask for room before they start, so a wrong `size_hint` does no harm.

## Use it with an AI model

[`skills/bit-vec-rattle`](skills/bit-vec-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method promises, and
how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bit-vec-rattle
/plugin install bit-vec-rattle@bit-vec-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bit-vec-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a file as bits, and prove that the program prints the index of the first 1.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bit_vec/src`](bit_vec/src) | The code, with its contracts |
| [`bit_vec/specs`](bit_vec/specs) | What the contracts mean, and lemmas for callers |
| [`bit_vec/proofs`](bit_vec/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The oracle makes 4,000 random runs of 60 to 100 calls with the Rust crate 0.10.2, on vectors of up to 10, 34, 130 and
400 bits. The proved program replays these 340,000 calls. After each one it compares the result, every bit, and the
words of `storage`, so a stray bit past the end would show. Results include the hash, the bytes, the text of `Display`
and `Debug`, and the iterators read from both ends in a mixed order. The [quickstart](#quickstart) has the commands.

A panic ends a program, so it can't be replayed. The oracle checks these with the Rust crate alone: in 35,889 calls it
panicked in the 22,994 for which the contracts here allow it, and in no other.

<details>
<summary><b>46 planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

**Making a vector, and bytes**

- `from_elem` leaves the unused bits of the last word set
- `from_bytes` says that there is one bit more
- it swaps the first two bytes of each word
- `to_bytes` loses the lowest bit of each eight
- `to_bytes` leaves out the last byte if that has only one bit
- `from_fn` calls the function with an index that is one too large

**One bit**

- `get` allows the length as an index
- so does `set`
- `set` clears the neighbour of the bit
- `push` shifts the bit by one place too few
- `push_within_capacity` gives back the opposite of the bit that has no room
- `pop` gives a bit from the middle
- `insert` allows an index past the end
- it refuses the length as an index
- it carries another bit into the next word
- it carries two bits
- `remove` puts the lowest bit of the next word one place too low
- it takes the last word away one bit too early

**Length**

- `truncate` leaves the unused bits set
- so does `grow`
- `grow` leaves out the first of the new bits in the last word
- `append` fills the last word with one bit too many
- it shifts the other vector's first word by one place too few
- it leaves a bit in the other vector
- `split_off` keeps one bit too many
- it copies from a wrong place
- it copies a word too many, like the crate's old fault

**Whole vectors**

- `fill` leaves the unused bits set
- so does `negate`
- so do `nor` and `xnor`
- `xnor` does what `xor` does
- `difference` takes the two the other way round
- a change in the last word isn't reported
- `or` and its like accept a second vector that is shorter
- `eq_vec` does too
- `eq_vec` leaves out the last bit
- `all` accepts any last word
- `all` accepts any earlier word that isn't 0
- `none` leaves out the highest bit of each word
- `count_ones` counts the zeros

**Traits and iterators**

- `==` accepts a longer second vector
- in `cmp`, a 1 comes before a 0
- `hash` takes the number of words for the length
- `Display` writes a 0 for a 1
- an iterator read from the back gives the first bit
- the `len` of an iterator forgets what was read from the front

Some proofs name the steps of the code, so a build also refuses a harmless change that gives a step another name. A bug
counts here only if its log shows more than that: a value that differs, an equation that no longer follows, or a goal of
the contract that stays open.

**Three changes that the build accepts.** `Debug` puts its spaces in the wrong places, `reserve` asks for no room, and
the `size_hint` of `blocks` is `(0, None)`. The contracts say nothing about these, and the replayed cases find all
three.

</details>

## Benchmarks

Nanoseconds for a vector of 1,024 and of 65,536 bits. The lower the better. `Rust` is `bit-vec` 0.10.2, compiled by
rustc 1.97 with LTO. The last column of each half is the same for a processor with AVX2, which a Rattle program always
needs.

| | 1,024 bits | Rust | Rust, AVX2 | 65,536 | Rust | Rust, AVX2 |
|:--|--:|--:|--:|--:|--:|--:|
| `push` each bit | **3,082** | 3,583 | 3,702 | **194,862** | 219,818 | 220,572 |
| `pop` each | **1,900** | 2,753 | 2,292 | **120,112** | 169,972 | 138,147 |
| `get` each | **1,212** | 1,941 | 1,877 | **77,983** | 120,813 | 117,426 |
| `set` each | **2,410** | 3,025 | 2,639 | **156,167** | 188,444 | 165,931 |
| `iter`, all of it | **670.2** | 970.3 | 947.4 | **43,136** | 59,485 | 57,491 |
| `collect` | **1,969** | 4,305 | 4,208 | **147,440** | 583,589 | 593,109 |
| `clone` | **17.6** | 23.6 | 21.9 | **127.6** | 138.0 | 147.1 |
| `from_elem` | **18.9** | 22.3 | 22.8 | 106.0 | **90.8** | 91.3 |
| `from_bytes` | **122.3** | 153.6 | 140.6 | **6,760** | 8,203 | 7,310 |
| `to_bytes` | **335.5** | 1,165 | 1,154 | **27,645** | 71,985 | 71,199 |
| `count_ones` | **11.4** | 34.4 | 23.9 | **470.3** | 1,937 | 1,461 |
| `or` | **7.5** | 10.3 | 7.7 | 166.6 | 398.6 | **152.4** |
| `xor` | 7.4 | 11.3 | **7.3** | 170.5 | 384.9 | **152.1** |
| `negate` | 5.3 | 5.4 | **3.9** | 99.0 | 198.5 | **97.7** |
| `all`, true | **16.6** | 26.6 | 26.5 | **937.4** | 1,521 | 1,461 |
| `none`, true | **16.8** | 18.7 | 18.8 | **949.8** | 1,127 | 1,072 |
| `==`, true | **8.7** | 36.9 | 36.7 | **165.5** | 2,281 | 2,209 |
| `cmp`, equal | **17.6** | 1,912 | 1,855 | **988.6** | 119,396 | 117,755 |
| `grow`, then `truncate` | **11.6** | 13.8 | 12.6 | 100.4 | 69.9 | **69.6** |
| `split_off`, then `append` | **131.1** | 202.6 | 235.3 | **6,976** | 10,634 | 12,643 |
| `insert`, then `remove` | 51.1 | 29.2 | **24.3** | 2,249 | 1,152 | **657.7** |

These are the best of 28 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that was busy with other work, so small
differences mean little. The largest gain is in `cmp`: the crate compares bit by bit, and this one skips equal
words. The clearest loss is in `insert` and `remove`. In 65,536 bits a pair takes 3.4 times as long as the crate's code
for AVX2, and in 1,024 bits twice as long. `from_elem`, and `grow` with `truncate`, are slower on long vectors. `or`,
`xor` and `negate` are up to an eighth slower than the crate's code for AVX2 on long vectors, and take one or two ns
more on some short ones. `bazel run //bench` also times 128 bits, and
`RUSTFLAGS="-C target-feature=+avx2" cargo run --release` in `bench/rust` times the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bit-vec` there.

### Should I take this or `fixedbitset-rattle`?

Take this one for a list whose length changes, or whose order matters. Take
[fixedbitset-rattle](https://github.com/jiayaoqijia/fixedbitset-rattle) for a set of numbers: it goes through the
numbers in the set, and joins sets of different lengths.

### Why does `from_bytes(&[1])` begin with zeros?

The highest bit of each byte comes first, as one writes numbers. In the words that `storage` shows, the first bit is
the lowest. Both are as in the Rust crate, and both are in the contracts.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bit_vec:bit_vec.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bit-vec-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bit-vec-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`bit-vec`](https://github.com/contain-rs/bit-vec) of the contain-rs project, which is under the
MIT or Apache-2.0 license, as you choose. Its authors have no part in this port. Definitions and proofs about words
began as copies from
[fixedbitset-rattle](https://github.com/jiayaoqijia/fixedbitset-rattle/tree/59e74573a99f2abd4d2cdb14620dd74f137413c6),
at commit `59e7457`. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
