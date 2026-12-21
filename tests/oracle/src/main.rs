// Copyright 2026 The bit-vec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on a `BitVec` to the file named on the command line, with what the Rust crate's vector
// gives and holds after each call. No call there panics.
//
// A line is `CALL A B BITS = ANSWER HELD WORDS`. BITS and HELD are the bits in their order, ANSWER and WORDS are
// numbers with commas between them, and `-` is an empty list. HELD is the vector after the call, and WORDS its
// `storage()`.
//
// It also checks that the crate panics exactly when the contracts here say so. A proved program can't replay that,
// because a panic ends it.

#[path = "../../vector_test/src/calls.rs"]
mod calls;

use bit_vec::BitVec;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Random(u64);

impl Random {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        ((self.word() >> 11) % limit as u64) as usize
    }

    fn bit(&mut self) -> bool {
        self.below(2) == 1
    }

    // Often at the edge of a word, or of a byte.
    fn length(&mut self, most: usize) -> usize {
        let near = [0, 1, 7, 8, 9, 31, 32, 33, 63, 64, 65, 95, 96, 97, 127, 128, 129, 160, 255, 256, 257, 384];
        match self.below(3) {
            0 => near[self.below(near.len())].min(most),
            _ => self.below(most + 1),
        }
    }

    // All 0, all 1, almost so, long runs, or anything.
    fn bits(&mut self, len: usize) -> Vec<bool> {
        let kind = self.below(8);
        let mut now = self.bit();
        (0..len)
            .map(|_| match kind {
                0 => false,
                1 => true,
                2 => self.below(100) == 0,
                3 => self.below(100) != 0,
                4 => {
                    now ^= self.below(40) == 0;
                    now
                }
                _ => self.bit(),
            })
            .collect()
    }
}

fn numbers(list: &[usize]) -> String {
    if list.is_empty() {
        return "-".to_string();
    }
    let shown: Vec<String> = list.iter().map(|x| x.to_string()).collect();
    shown.join(",")
}

fn bits(list: &[bool]) -> String {
    if list.is_empty() {
        return "-".to_string();
    }
    list.iter().map(|&bit| if bit { '1' } else { '0' }).collect()
}

const MAKING: [&str; 7] = ["new", "default", "from_elem", "with_capacity", "from_bytes", "from_fn", "collect"];
const ASKING: [&str; 7] = ["ask", "ask", "to_bytes", "iter", "into_iter", "blocks", "shown"];
const WHOLE: [&str; 5] = ["fill", "set_all", "clear", "negate", "remove_all"];
const JOINING: [&str; 10] =
    ["or", "and", "difference", "xor", "nand", "nor", "xnor", "union", "intersect", "eq_vec"];

fn run(random: &mut Random, most: usize, calls: usize, out: &mut impl Write) {
    let mut vector = BitVec::new();
    for turn in 0..calls {
        let len = vector.len();
        let room = most - len.min(most);
        let (mut a, b) = (0, random.bit());
        let mut given = Vec::new();
        let name = match random.below(if turn == 0 { 2 } else { 60 }) {
            0 | 1 => {
                a = random.length(most);
                let name = MAKING[random.below(7)];
                if ["from_bytes", "from_fn", "collect"].contains(&name) {
                    given = random.bits(a);
                }
                name
            }
            2 | 3 => {
                let more = random.length(room);
                given = random.bits(more);
                ["extend", "append", "append"][random.below(3)]
            }
            4 | 5 => {
                a = random.below(len + 40);
                "get"
            }
            6..=8 if len > 0 => {
                a = random.below(len);
                "set"
            }
            9..=11 if room > 0 => "push",
            12 | 13 => "pop",
            14..=17 if room > 0 => {
                a = random.length(len);
                "insert"
            }
            18..=21 if len > 0 => {
                a = random.length(len - 1);
                "remove"
            }
            22 | 23 if room > 0 => "push_within_capacity",
            24 | 25 => {
                a = random.length(most);
                "truncate"
            }
            26..=30 => {
                a = random.length(room);
                "grow"
            }
            31 => {
                a = random.length(most);
                ["reserve", "reserve_exact", "shrink_to_fit"][random.below(3)]
            }
            32..=34 => {
                a = random.length(len);
                "split_off"
            }
            35..=38 => WHOLE[random.below(5)],
            39..=47 => {
                a = random.below(256);
                ASKING[random.below(7)]
            }
            48..=52 => {
                given = calls::held(&vector);
                match random.below(4) {
                    0 => {}
                    1 if len > 0 => given[random.below(len)] ^= true,
                    2 if len > 0 => given.truncate(random.below(len)),
                    _ => {
                        let other = random.length(most);
                        given = random.bits(other);
                    }
                }
                "compare"
            }
            _ => {
                given = random.bits(len);
                if random.below(4) == 0 {
                    // Its own bits, or their opposites, so that often nothing changes.
                    given = calls::held(&vector);
                    if random.bit() {
                        given.iter_mut().for_each(|bit| *bit ^= true);
                    }
                }
                JOINING[random.below(10)]
            }
        };
        let answer = calls::call(&mut vector, name, a, b, &given).unwrap();
        let held = calls::held(&vector);
        let words = calls::words(&vector);
        let (given, answer, held, words) = (bits(&given), numbers(&answer), bits(&held), numbers(&words));
        writeln!(out, "{name} {a} {} {given} = {answer} {held} {words}", b as u8).unwrap();
    }
}

fn panics<T>(call: impl FnOnce() -> T) -> bool {
    catch_unwind(AssertUnwindSafe(call)).is_err()
}

// How many calls panicked, and how many didn't.
fn panics_as_proved(random: &mut Random) -> (usize, usize) {
    let mut counts = (0, 0);
    let mut check = |name: &str, panicked: bool, proved: bool| {
        assert_eq!(panicked, proved, "{name}");
        if panicked {
            counts.0 += 1;
        } else {
            counts.1 += 1;
        }
    };
    for _ in 0..2000 {
        let len = random.length(140);
        let bits = random.bits(len);
        let vector: BitVec = bits.iter().copied().collect();
        let at = random.length(140);
        let near = [len, len.saturating_sub(1), len + 1, at][random.below(4)];
        let b = random.bit();
        check("set", panics(|| vector.clone().set(near, b)), len <= near);
        check("index", panics(|| vector[near]), len <= near);
        check("insert", panics(|| vector.clone().insert(near, b)), len < near);
        check("remove", panics(|| vector.clone().remove(near)), len <= near);
        check("split_off", panics(|| vector.clone().split_off(near)), len < near);
        check("truncate", panics(|| vector.clone().truncate(near)), false);
        check("get", panics(|| vector.get(near)), false);
        check("eq_vec", panics(|| vector.eq_vec(&vec![b; near])), len != near);
        let other = BitVec::from_elem(near, b);
        for (name, join) in [
            ("or", BitVec::or as fn(&mut BitVec, &BitVec) -> bool),
            ("and", BitVec::and),
            ("difference", BitVec::difference),
            ("xor", BitVec::xor),
            ("nand", BitVec::nand),
            ("nor", BitVec::nor),
            ("xnor", BitVec::xnor),
        ] {
            check(name, panics(|| join(&mut vector.clone(), &other)), len != near);
        }
        // One bit too many for a `usize`, or far more.
        if len > 0 {
            let more = usize::MAX - [len - 1, random.below(len)][random.below(2)];
            check("grow", panics(|| vector.clone().grow(more, b)), true);
            check("reserve", panics(|| vector.clone().reserve(more)), true);
            check("reserve_exact", panics(|| vector.clone().reserve_exact(more)), true);
        }
    }
    counts
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for _ in 0..1000 {
        run(&mut random, 10, 60, &mut out);
        run(&mut random, 34, 80, &mut out);
        run(&mut random, 130, 100, &mut out);
        run(&mut random, 400, 100, &mut out);
    }
    out.flush().unwrap();

    std::panic::set_hook(Box::new(|_| {}));
    let (panicked, finished) = panics_as_proved(&mut random);
    // Its `size_hint` says nothing of the length, which `len` relies on.
    let owned_len_panics = panics(|| BitVec::from_elem(40, true).into_iter().len());
    let _ = std::panic::take_hook();
    println!("{panicked} calls panicked and {finished} didn't, as the contracts say");
    println!("`into_iter().len()` of the Rust crate panics: {owned_len_panics}");
}
