// Copyright 2026 The num-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Makes the calls in the files named on the command line, which tests/oracle wrote. It compares what each call gives
// with what the Rust crate gave.

mod calls;

// Here these methods need no trait.
mod traits {}

use calls::Given;
use num_bigint::{BigInt, BigUint, Sign};
use std::hash::{DefaultHasher, Hash, Hasher};

fn passes(line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').collect();
    let given = Given {
        a: calls::read(words[1]),
        b: calls::read(words[2]),
        c: calls::read(words[3]),
        n: words[4].parse().unwrap(),
        text: words[5][1..].to_string(),
    };
    let expected: Vec<&str> = words[7].split(',').collect();
    match calls::call(words[0], &given) {
        Some(answers) => answers.len() == expected.len() && answers.iter().zip(expected).all(|(a, b)| a == b),
        None => false,
    }
}

fn hash_of<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

// The inverse is below the modulus. The Rust crate gives 1 and -1 here.
fn inverses_modulo_one() {
    let (one, three) = (BigInt::one(), BigInt::from(3));
    assert!((-&three).modinv(&one) == Some(BigInt::ZERO) && three.modinv(&-&one) == Some(BigInt::ZERO));
    assert!(three.modinv(&one) == Some(BigInt::ZERO));
}

// What the calls leave out.
fn other_functions() {
    assert!(BigUint::default() == BigUint::zero() && BigInt::default() == BigInt::ZERO && BigUint::ZERO.is_zero());
    let big = BigUint::one() << 100u32;
    let same = (BigUint::one() << 101u32) >> 1u32;
    assert!(hash_of(&big) == hash_of(&same) && hash_of(&big) != hash_of(&(&same + 1u32)));
    let negative = -BigInt::from(big.clone());
    assert!(hash_of(&negative) == hash_of(&negative.clone()) && hash_of(&negative) != hash_of(&-&negative));
    assert!(negative.clone().into_parts() == (Sign::Minus, big.clone()));
    assert!(negative.sign() == Sign::Minus && -Sign::Minus == Sign::Plus && -Sign::NoSign == Sign::NoSign);
    assert!(negative.clone().into_biguint().is_none() && (-&negative).into_biguint() == Some(big.clone()));
    assert!(BigInt::from_biguint(Sign::NoSign, big.clone()).is_zero());
    let error = u64::try_from(negative.clone()).unwrap_err();
    assert!(error.to_string() == "out of range conversion regarding big integer attempted");
    assert!(error.into_original() == negative);
    let mut number = big;
    number.set_one();
    assert!(number.is_one());
    number.assign_from_slice(&[1, 2, 0]);
    assert!(number.to_u64() == Some(0x2_0000_0001));
    number.set_zero();
    assert!(number.is_zero());
    let mut integer = negative;
    integer.assign_from_slice(Sign::Minus, &[7]);
    assert!(integer.to_i64() == Some(-7));
    integer.set_one();
    assert!(integer.is_one());
    integer.set_zero();
    assert!(integer.is_zero());
}

fn main() {
    inverses_modulo_one();
    other_functions();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            if passes(line) {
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
