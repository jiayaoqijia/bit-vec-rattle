// Copyright 2026 The bit-vec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares what each
// call gives and leaves with what the Rust crate's vector gave and had.

mod calls;

use bit_vec::BitVec;

fn number(shown: &str) -> usize {
    let mut n: usize = 0;
    for c in shown.bytes() {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &str) -> Vec<usize> {
    if shown == "-" { Vec::new() } else { shown.split(',').map(number).collect() }
}

fn bits(shown: &str) -> Vec<bool> {
    if shown == "-" { Vec::new() } else { shown.bytes().map(|c| c == b'1').collect() }
}

// Whether the call gives and leaves what the line says.
fn passes(vector: &mut BitVec, line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').collect();
    let answer = calls::call(vector, words[0], number(words[1]), words[2] == "1", &bits(words[3]));
    answer == Some(numbers(words[5]))
        && calls::held(vector) == bits(words[6])
        && calls::words(vector) == numbers(words[7])
}

// The Rust crate's `len` panics here.
fn length_of_an_owned_iterator() {
    let mut left = BitVec::from_elem(40, true).into_iter();
    assert!(left.len() == 40 && left.size_hint() == (40, Some(40)));
    left.next();
    left.next_back();
    assert!(left.len() == 38);
}

fn main() {
    length_of_an_owned_iterator();
    let mut passed: usize = 0;
    let mut failed: usize = 0;
    for path in std::env::args().skip(1) {
        let mut vector = BitVec::new();
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            if passes(&mut vector, line) {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {line}");
                }
            }
        }
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
