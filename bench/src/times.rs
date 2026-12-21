// Copyright 2026 The bit-vec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times vectors of 128, 1024 and 65536 bits. This file also compiles against the Rust crate `bit-vec`, with which it
// compares: see README.md.

use bit_vec::BitVec;
use std::hint::black_box;
use std::time::Instant;

// The best of a few runs, each of which does `rounds` rounds of about `work` steps.
fn report<F: FnMut(usize) -> usize>(name: &str, size: usize, work: usize, mut run: F) {
    let rounds = 10_000_000 / (work + 20);
    let mut best = u64::MAX;
    for _ in 0..7 {
        let start = Instant::now();
        black_box(run(rounds));
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let tenths = best * 10 / rounds as u64;
    println!("{:<26} {:>5} {:>8}.{} ns", name, size, tenths / 10, tenths % 10);
}

fn random(size: usize, mut seed: usize) -> BitVec {
    let mut bits = BitVec::new();
    for _ in 0..size {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        bits.push(seed >> 20 & 1 == 1);
    }
    bits
}

pub fn all() {
    for size in [128, 1024, 65536] {
        let words = size / 32;
        let one = random(size, 0x9E37_79B9_7F4A_7C15);
        let other = random(size, 0x2545_F491_4F6C_DD1D);
        let bytes = one.to_bytes();

        // Rattle checks a `+` here and a Rust release build doesn't, so the loops add without a check.
        report("push", size, size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut bits = BitVec::new();
                for i in 0..size {
                    bits.push(black_box(i) & 5 == 1);
                }
                sum = sum.wrapping_add(black_box(&bits).len());
            }
            sum
        });
        report("pop", size, size * 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let mut bits = one.clone();
                while let Some(bit) = bits.pop() {
                    sum = sum.wrapping_add(bit as usize);
                }
            }
            sum
        });
        report("get", size, size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let bits = black_box(&one);
                for i in 0..size {
                    if bits.get(black_box(i)) == Some(true) {
                        sum = sum.wrapping_add(1);
                    }
                }
            }
            sum
        });
        report("set", size, size, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                for i in 0..size {
                    bits.set(black_box(i), i & 5 == 1);
                }
            }
            black_box(&bits).len()
        });
        report("iter", size, size, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                for bit in black_box(&one).iter() {
                    sum = sum.wrapping_add(bit as usize);
                }
            }
            sum
        });
        report("collect", size, size * 2, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                let bits: BitVec = black_box(&one).iter().collect();
                sum = sum.wrapping_add(black_box(&bits).len());
            }
            sum
        });
        report("clone", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&black_box(&one).clone()).len());
            }
            sum
        });
        report("from_elem", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&BitVec::from_elem(black_box(size - 3), true)).len());
            }
            sum
        });
        report("from_bytes", size, words * 4, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&BitVec::from_bytes(black_box(&bytes))).len());
            }
            sum
        });
        report("to_bytes", size, words * 4, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&black_box(&one).to_bytes()).len());
            }
            sum
        });
        report("count_ones", size, words, |rounds| {
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&one).count_ones() as usize);
            }
            sum
        });
        report("or", size, words, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                black_box(black_box(&mut bits).or(black_box(&other)));
            }
            black_box(&bits).len()
        });
        report("xor", size, words, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                black_box(black_box(&mut bits).xor(black_box(&other)));
            }
            black_box(&bits).len()
        });
        report("negate", size, words, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                black_box(&mut bits).negate();
            }
            black_box(&bits).len()
        });
        report("all, true", size, words, |rounds| {
            let bits = BitVec::from_elem(size, true);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&bits).all() as usize);
            }
            sum
        });
        report("none, true", size, words, |rounds| {
            let bits = BitVec::from_elem(size, false);
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add(black_box(&bits).none() as usize);
            }
            sum
        });
        report("==, true", size, words, |rounds| {
            let same = one.clone();
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add((black_box(&one) == black_box(&same)) as usize);
            }
            sum
        });
        report("cmp, equal", size, size, |rounds| {
            let same = one.clone();
            let mut sum: usize = 0;
            for _ in 0..rounds {
                sum = sum.wrapping_add((black_box(&one) < black_box(&same)) as usize);
            }
            sum
        });
        report("grow, truncate", size, words, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                bits.truncate(black_box(7));
                bits.grow(black_box(size - 9), true);
            }
            black_box(&bits).len()
        });
        report("split_off, append", size, words * 2, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                let mut rest = bits.split_off(black_box(21));
                bits.append(black_box(&mut rest));
            }
            black_box(&bits).len()
        });
        report("insert, remove", size, words * 2, |rounds| {
            let mut bits = one.clone();
            for _ in 0..rounds {
                bits.insert(black_box(5), true);
                black_box(bits.remove(black_box(9)));
            }
            black_box(&bits).len()
        });
        println!();
    }
}
