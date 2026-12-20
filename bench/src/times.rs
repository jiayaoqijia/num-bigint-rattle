// Copyright 2026 The num-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times numbers of 64, 256, 2048 and 32768 bits. This file also compiles against the Rust crate `num-bigint`, with
// which it compares: see README.md.

#[allow(unused_imports)]
use crate::traits::*;
use num_bigint::{BigInt, BigUint};
use std::hint::black_box;
use std::time::Instant;

// The best of a few runs, each of which takes about 10 ms.
fn report<F: FnMut()>(name: &str, bits: usize, mut once: F) {
    let mut rounds: u64 = 1;
    let mut best = u64::MAX;
    let mut runs = 0;
    while runs < 7 {
        let start = Instant::now();
        for _ in 0..rounds {
            once();
        }
        let nanos = start.elapsed().as_nanos() as u64;
        if nanos < 5_000_000 && rounds < 1 << 40 {
            rounds *= 2;
            continue;
        }
        runs += 1;
        best = best.min(nanos * 10 / rounds);
    }
    println!("{:<22} {:>6} {:>9}.{} ns", name, bits, best / 10, best % 10);
}

struct Random(u64);

impl Random {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    // A number of just so many bits. It is odd.
    fn number(&mut self, bits: usize) -> BigUint {
        let mut bytes: Vec<u8> = Vec::new();
        for _ in 0..bits / 8 {
            bytes.push(self.word() as u8);
        }
        bytes[0] |= 1;
        let last = bytes.len() - 1;
        bytes[last] |= 0x80;
        BigUint::from_bytes_le(&bytes)
    }
}

pub fn all() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    for bits in [64, 256, 2048, 32768] {
        let a = random.number(bits);
        let b = random.number(bits);
        let product = &a * &b;
        let text = a.to_string();
        let bytes = a.to_bytes_be();
        let negative = -BigInt::from(b.clone());
        let positive = BigInt::from(a.clone());
        let (a, b, product) = (&a, &b, &product);

        report("a + b", bits, || {
            black_box(black_box(a) + black_box(b));
        });
        report("a += b, a -= b", bits, || {
            let mut sum = black_box(product).clone();
            sum += black_box(b);
            sum -= black_box(b);
            black_box(&sum);
        });
        report("signed a + b", bits, || {
            black_box(black_box(&positive) + black_box(&negative));
        });
        report("a.cmp(&b)", bits, || {
            black_box(black_box(a).cmp(black_box(b)));
        });
        report("a * b", bits, || {
            black_box(black_box(a) * black_box(b));
        });
        report("a * b / b", bits, || {
            black_box(black_box(product) / black_box(b));
        });
        report("a % u64", bits, || {
            black_box(black_box(a) % black_box(0x1234_5678_9ABC_DEF1u64));
        });
        report("a << 13", bits, || {
            black_box(black_box(a) << black_box(13usize));
        });
        report("to_string", bits, || {
            black_box(black_box(a).to_string());
        });
        report("parse", bits, || {
            let number: Result<BigUint, _> = black_box(text.as_str()).parse();
            black_box(number.is_ok());
        });
        report("to_bytes_be", bits, || {
            black_box(black_box(a).to_bytes_be());
        });
        report("from_bytes_be", bits, || {
            black_box(BigUint::from_bytes_be(black_box(&bytes)));
        });
        if bits < 32768 {
            report("a.modpow(b, m)", bits, || {
                black_box(black_box(a).modpow(black_box(b), black_box(b)));
            });
            report("a.modinv(&b)", bits, || {
                black_box(black_box(a).modinv(black_box(b)));
            });
        }
        report("a.gcd(&b)", bits, || {
            black_box(black_box(a).gcd(black_box(b)));
        });
        report("a.sqrt()", bits, || {
            black_box(black_box(a).sqrt());
        });
    }
}
