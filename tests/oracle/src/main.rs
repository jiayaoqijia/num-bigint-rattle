// Copyright 2026 The num-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random calls on big integers, with what the Rust crate gives. No call here panics.
//
// A line is `CALL A B C N 'TEXT = ANSWERS`. A, B and C are in hexadecimal, and commas stand between the answers.

#[path = "../../vector_test/src/calls.rs"]
mod calls;

mod traits {
    pub use num_bigint::ToBigInt;
    pub use num_integer::Integer;
    pub use num_traits::{
        CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, Euclid, Num, One, Signed, ToPrimitive, Zero,
    };
}

use calls::Given;
use num_bigint::{BigInt, BigUint, Sign};
use num_traits::{One, Zero};

struct Random(u64);

impl Random {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.word() % limit as u64) as usize
    }

    // Often next to a power of 2, or with long runs of the same bit.
    fn integer(&mut self, most: usize) -> BigInt {
        let bits = match self.below(4) {
            0 => [0, 1, 8, 31, 32, 63, 64, 65, 127, 128, 129, 192, 256][self.below(13)].min(most),
            1 => self.below(most.min(130) + 1),
            _ => self.below(most + 1),
        };
        let mut number = match self.below(5) {
            0 => BigUint::one() << bits,
            1 => {
                let mut runs = BigUint::zero();
                let mut left = bits;
                while left > 0 {
                    let run = (1 + self.below(150)).min(left);
                    runs <<= run;
                    if self.below(2) == 0 {
                        runs += (BigUint::one() << run) - 1u32;
                    }
                    left -= run;
                }
                runs
            }
            _ => {
                let bytes: Vec<u8> = (0..bits.div_ceil(8)).map(|_| self.word() as u8).collect();
                BigUint::from_bytes_le(&bytes) >> (bits.next_multiple_of(8) - bits)
            }
        };
        match self.below(8) {
            0 => number += 1u32,
            1 if !number.is_zero() => number -= 1u32,
            _ => {}
        }
        BigInt::from_biguint(if self.below(2) == 0 { Sign::Minus } else { Sign::Plus }, number)
    }

    // A small number, at times at an end of the range.
    fn small(&mut self) -> u64 {
        let word = self.word();
        match self.below(6) {
            0 => word % 4,
            1 => 255 - word % 3,
            2 => u64::MAX - word % 3,
            3 => (1 << 63) - word % 2,
            4 => word >> self.below(64),
            _ => word,
        }
    }

    // Digits in this base, at times with a sign, underscores or something wrong.
    fn text(&mut self, number: &BigInt, radix: u32) -> String {
        let mut text = number.to_str_radix(radix).into_bytes();
        if self.below(4) == 0 {
            text.make_ascii_uppercase();
        }
        for _ in 0..self.below(3) {
            let extra = b"_+-0z9 gG\x7f"[self.below(10)];
            let at = if self.below(2) == 0 { 0 } else { self.below(text.len() + 1) };
            if extra != b' ' {
                text.insert(at, extra);
            }
        }
        if self.below(40) == 0 {
            text.truncate(self.below(2));
        }
        String::from_utf8(text).unwrap()
    }
}

// How long the numbers may be, and the call.
const CALLS: [(&str, usize); 20] = [
    ("add", 900),
    ("subtract", 900),
    ("multiply", 5_000),
    ("multiply", 600),
    ("divide", 1_500),
    ("divide", 400),
    ("compare", 300),
    ("logic", 700),
    ("shift", 700),
    ("bit", 400),
    ("look", 600),
    ("pow", 200),
    ("modpow", 400),
    ("modinv", 300),
    ("root", 1_500),
    ("divisor", 500),
    ("text", 700),
    ("parse", 400),
    ("radix", 700),
    ("bytes", 500),
];

fn main() {
    let count: usize = std::env::args().nth(1).map_or(1_000, |n| n.parse().unwrap());
    let seed: u64 = std::env::args().nth(2).map_or(1, |n| n.parse().unwrap());
    let mut random = Random(0x9e37_79b9_7f4a_7c15 ^ seed);
    for _ in 0..count {
        let (mut name, most) = CALLS[random.below(CALLS.len())];
        match random.below(12) {
            0 => name = "small",
            1 => name = "convert",
            _ => {}
        }
        // Now and then both are long, and as long texts need.
        let most = if name == "text" && random.below(30) == 0 { 12_000 } else { most };
        let a = random.integer(most);
        let mut b = match random.below(6) {
            0 => a.clone(),
            1 => -&a + 1,
            _ => random.integer(most),
        };
        let mut c = random.integer(most);
        let mut n = random.small();
        match name {
            "shift" | "bit" => n %= 500,
            "pow" => n %= 12,
            "modpow" => {
                if c.is_zero() {
                    c = BigInt::one();
                }
            }
            "modinv" => {
                // For the modulus 1 and a negative number, and for -1 and a positive one, the Rust crate gives the
                // modulus and not 0.
                if b.is_zero() || b.magnitude().is_one() {
                    b = BigInt::from(2 + random.below(3));
                }
            }
            "text" | "parse" => n = if random.below(2) == 0 { 10 } else { 2 + n % 35 },
            "radix" => n = 2 + n % 255,
            _ => {}
        }
        let text = if name == "parse" { random.text(&a, n as u32) } else { String::new() };
        let shown = [calls::shown(&a), calls::shown(&b), calls::shown(&c)].join(" ");
        let line = format!("{name} {shown} {n} '{text}");
        let answers = calls::call(name, &Given { a, b, c, n, text }).unwrap();
        println!("{line} = {}", answers.join(","));
    }
}
