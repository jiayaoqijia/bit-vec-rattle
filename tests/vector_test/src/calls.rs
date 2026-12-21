// Copyright 2026 The bit-vec-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that tests/oracle makes on the Rust crate's vector and vector_test on this one, so that both run the same
// source. Each gives its answer as numbers.

use bit_vec::BitVec;
use std::hash::{DefaultHasher, Hash, Hasher};

fn vector_of(bits: &[bool]) -> BitVec {
    let mut made = BitVec::new();
    for &bit in bits {
        made.push(bit);
    }
    made
}

// The bits, read one at a time.
pub fn held(bits: &BitVec) -> Vec<bool> {
    let mut all = Vec::new();
    for i in 0..bits.len() {
        all.push(bits[i]);
    }
    all
}

pub fn words(bits: &BitVec) -> Vec<usize> {
    bits.storage().iter().map(|&word| word as usize).collect()
}

// From both ends, as the bits of `turns` say, until the iterator is at its end.
fn from_both_ends<T, I: DoubleEndedIterator<Item = T>>(mut left: I, turns: usize) -> Vec<T> {
    let mut all = Vec::new();
    let mut turn = 0;
    loop {
        let next = if turns >> (turn % 8) & 1 == 0 { left.next() } else { left.next_back() };
        match next {
            Some(item) => all.push(item),
            None => break,
        }
        turn += 1;
    }
    assert!(left.next().is_none() && left.next_back().is_none());
    all
}

fn bounds<I: Iterator>(left: I) -> Vec<usize> {
    let (least, most) = left.size_hint();
    vec![least, most.unwrap_or(usize::MAX)]
}

fn numbers(bits: Vec<bool>) -> Vec<usize> {
    bits.iter().map(|&bit| bit as usize).collect()
}

fn maybe(bit: Option<bool>) -> Vec<usize> {
    match bit {
        Some(bit) => vec![bit as usize],
        None => Vec::new(),
    }
}

fn text(shown: String) -> Vec<usize> {
    shown.bytes().map(|byte| byte as usize).collect()
}

fn hash_of(bits: &BitVec) -> u64 {
    let mut hasher = DefaultHasher::new();
    bits.hash(&mut hasher);
    hasher.finish()
}

// `a`, `b` and `given` are what the call takes. For a call on two vectors, `given` is the other one. `None` is for a
// name that isn't known.
#[allow(deprecated)]
pub fn call(bits: &mut BitVec, name: &str, a: usize, b: bool, given: &[bool]) -> Option<Vec<usize>> {
    let mut answer = Vec::new();
    match name {
        "new" => *bits = BitVec::new(),
        "default" => *bits = BitVec::default(),
        "from_elem" => *bits = BitVec::from_elem(a, b),
        "with_capacity" => {
            *bits = BitVec::with_capacity(a);
            answer.push((bits.capacity() >= a) as usize);
        }
        "from_bytes" => {
            let mut bytes: Vec<u8> = Vec::new();
            for eight in given.chunks(8) {
                let mut byte: u8 = 0;
                for &bit in eight {
                    byte = byte << 1 | bit as u8;
                }
                bytes.push(byte);
            }
            *bits = BitVec::from_bytes(&bytes);
        }
        "from_fn" => {
            let mut calls = Vec::new();
            *bits = BitVec::from_fn(given.len(), |i| {
                calls.push(i);
                given[i]
            });
            answer = calls;
        }
        "collect" => *bits = given.iter().copied().collect(),
        "extend" => bits.extend(given.iter().copied()),

        "get" => answer = maybe(bits.get(a)),
        "set" => bits.set(a, b),
        "push" => bits.push(b),
        "pop" => answer = maybe(bits.pop()),
        "insert" => bits.insert(a, b),
        "remove" => answer.push(bits.remove(a) as usize),
        "push_within_capacity" => {
            bits.shrink_to_fit();
            let result = bits.push_within_capacity(b);
            answer.push((result == Ok(())) as usize);
            answer.push((result == Err(b)) as usize);
        }

        "truncate" => bits.truncate(a),
        "grow" => bits.grow(a, b),
        "reserve" => {
            bits.reserve(a);
            answer.push((bits.capacity() >= bits.len() + a) as usize);
        }
        "reserve_exact" => {
            bits.reserve_exact(a);
            answer.push((bits.capacity() >= bits.len() + a) as usize);
        }
        "shrink_to_fit" => bits.shrink_to_fit(),
        "remove_all" => bits.remove_all(),
        "append" => {
            let mut other = vector_of(given);
            bits.append(&mut other);
            answer.extend([other.len(), other.storage().len()]);
        }
        "split_off" => {
            let rest = bits.split_off(a);
            answer.push(rest.len());
            answer.extend(numbers(held(&rest)));
            answer.extend(words(&rest));
            answer.push(rest.count_zeros() as usize);
        }

        "fill" => bits.fill(b),
        "set_all" => bits.set_all(),
        "clear" => bits.clear(),
        "negate" => bits.negate(),

        "or" => answer.push(bits.or(&vector_of(given)) as usize),
        "and" => answer.push(bits.and(&vector_of(given)) as usize),
        "difference" => answer.push(bits.difference(&vector_of(given)) as usize),
        "xor" => answer.push(bits.xor(&vector_of(given)) as usize),
        "nand" => answer.push(bits.nand(&vector_of(given)) as usize),
        "nor" => answer.push(bits.nor(&vector_of(given)) as usize),
        "xnor" => answer.push(bits.xnor(&vector_of(given)) as usize),
        "union" => answer.push(bits.union(&vector_of(given)) as usize),
        "intersect" => answer.push(bits.intersect(&vector_of(given)) as usize),
        "eq_vec" => answer.push(bits.eq_vec(given) as usize),

        "ask" => {
            answer.extend([bits.len(), bits.count_ones() as usize, bits.count_zeros() as usize]);
            answer.extend([bits.is_empty(), bits.all(), bits.any(), bits.none()].map(|b| b as usize));
            answer.push(hash_of(bits) as usize);
        }
        "to_bytes" => answer = bits.to_bytes().iter().map(|&byte| byte as usize).collect(),
        "iter" => {
            answer = numbers(from_both_ends(bits.iter(), a));
            answer.push(bits.iter().len());
            answer.extend(bounds(bits.iter()));
        }
        "into_iter" => answer = numbers(from_both_ends(bits.clone().into_iter(), a)),
        "blocks" => {
            answer = from_both_ends(bits.blocks(), a).iter().map(|&word| word as usize).collect();
            answer.push(bits.blocks().len());
            answer.extend(bounds(bits.blocks()));
        }
        "shown" => answer = text(format!("{bits} {bits:?} {bits:#?} {bits:>9}")),
        "compare" => {
            let other = vector_of(given);
            answer.extend([*bits == other, *bits < other, *bits >= other, *bits == bits.clone()].map(|b| b as usize));
            answer.push(((*bits).cmp(&other) as i32 + 1) as usize);
            answer.push((hash_of(bits) == hash_of(&other)) as usize);
        }
        _ => return None,
    }
    Some(answer)
}
