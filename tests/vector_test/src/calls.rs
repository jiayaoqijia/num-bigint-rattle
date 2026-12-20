// Copyright 2026 The num-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The calls that tests/oracle makes on the Rust crate's numbers and vector_test on these, so that both run the same
// source. Each gives its answers as text.

#[allow(unused_imports)]
use crate::traits::*;
use num_bigint::{BigInt, BigUint, Sign};
use std::cmp::Ordering;
use std::fmt::Display;

// What a call takes: three integers, a small number and a text.
pub struct Given {
    pub a: BigInt,
    pub b: BigInt,
    pub c: BigInt,
    pub n: u64,
    pub text: String,
}

// ---- Numbers as text, without the library's own

fn hex(bytes: &[u8]) -> String {
    let mut text = String::new();
    for &byte in bytes {
        for half in [byte >> 4, byte & 15] {
            text.push((if half < 10 { b'0' + half } else { b'a' + half - 10 }) as char);
        }
    }
    text
}

fn natural(number: &BigUint) -> String {
    hex(&number.to_bytes_be())
}

pub fn shown(number: &BigInt) -> String {
    let (sign, bytes) = number.to_bytes_be();
    format!("{}{}", if sign == Sign::Minus { "-" } else { "" }, hex(&bytes))
}

// The oracle has no use for it.
#[allow(dead_code)]
pub fn read(text: &str) -> BigInt {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (Sign::Minus, rest),
        None => (Sign::Plus, text),
    };
    let mut bytes = Vec::new();
    // An odd number of digits begins with half a byte.
    let mut is_low = digits.len() % 2 == 1;
    let mut high = 0;
    for digit in digits.bytes() {
        let value = if digit <= b'9' { digit - b'0' } else { digit - b'a' + 10 };
        if is_low {
            bytes.push(high * 16 + value);
        } else {
            high = value;
        }
        is_low = !is_low;
    }
    BigInt::from_bytes_be(sign, &bytes)
}

// ---- Answers

struct Answers(Vec<String>);

impl Answers {
    fn naturals<const N: usize>(&mut self, all: [&BigUint; N]) {
        for number in all {
            self.0.push(natural(number));
        }
    }

    fn integers<const N: usize>(&mut self, all: [&BigInt; N]) {
        for number in all {
            self.0.push(shown(number));
        }
    }

    fn texts<const N: usize>(&mut self, all: [String; N]) {
        for text in all {
            self.0.push(text);
        }
    }

    fn plain<T: Display>(&mut self, value: T) {
        self.0.push(value.to_string());
    }

    fn maybe<T: Display>(&mut self, value: Option<T>) {
        match value {
            Some(value) => self.plain(value),
            None => self.0.push("none".to_string()),
        }
    }

    fn maybe_natural(&mut self, value: Option<BigUint>) {
        match value {
            Some(value) => self.naturals([&value]),
            None => self.0.push("none".to_string()),
        }
    }

    fn maybe_integer(&mut self, value: Option<BigInt>) {
        match value {
            Some(value) => self.integers([&value]),
            None => self.0.push("none".to_string()),
        }
    }
}

// All forms of an operator give the same, so only one answer is shown.
macro_rules! forms {
    ($a:expr, $b:expr, $op:tt, $assign:tt) => {{
        let one = &$a $op &$b;
        let mut other = $a.clone();
        other $assign &$b;
        let mut last = $a.clone();
        last $assign $b.clone();
        assert!(one == $a.clone() $op $b.clone() && one == $a.clone() $op &$b && one == &$a $op $b.clone());
        assert!(one == other && one == last);
        one
    }};
}

// The same with a small number on either side. `%` and `/` need both not to be 0.
macro_rules! small_forms {
    ($T:ty, $N:ty, $a:expr, $small:expr, [$($op:tt $assign:tt)*]) => {{
        let small: $T = $small;
        let as_number = <$N>::from(small);
        let mut all = Vec::new();
        $(
            let one = &$a $op small;
            let mut other = $a.clone();
            other $assign small;
            assert!(one == $a.clone() $op small && one == other && one == &$a $op &as_number);
            let back = small $op &$a;
            assert!(back == small $op $a.clone() && back == &as_number $op &$a);
            all.push(one);
            all.push(back);
        )*
        all
    }};
}

fn ordering(order: Ordering) -> &'static str {
    match order {
        Ordering::Less => "less",
        Ordering::Equal => "equal",
        Ordering::Greater => "greater",
    }
}

// `None` is for a name that isn't known.
pub fn call(name: &str, given: &Given) -> Option<Vec<String>> {
    let Given { a, b, c, n, text } = given;
    let n = *n;
    let (x, y, z) = (a.magnitude(), b.magnitude(), c.magnitude());
    let mut out = Answers(Vec::new());
    match name {
        "add" => {
            out.integers([&forms!(*a, *b, +, +=), &-a, &-a.clone(), &a.checked_add(b).unwrap()]);
            out.naturals([&forms!(*x, *y, +, +=), &x.checked_add(y).unwrap()]);
        }
        "subtract" => {
            out.integers([&forms!(*a, *b, -, -=), &(b - a), &a.abs_sub(b), &a.checked_sub(b).unwrap()]);
            let (less, more) = if x < y { (x, y) } else { (y, x) };
            out.naturals([&forms!(*more, *less, -, -=)]);
            out.maybe_natural(x.checked_sub(y));
        }
        "multiply" => {
            out.integers([&forms!(*a, *b, *, *=), &a.checked_mul(b).unwrap()]);
            out.naturals([&forms!(*x, *y, *, *=), &x.checked_mul(y).unwrap()]);
        }
        "divide" => {
            out.maybe_integer(a.checked_div(b));
            out.maybe_natural(x.checked_div(y));
            if y.is_zero() {
                return Some(out.0);
            }
            out.integers([&forms!(*a, *b, /, /=), &forms!(*a, *b, %, %=), &a.div_rem(b).0, &a.div_rem(b).1]);
            out.integers([&a.div_floor(b), &a.mod_floor(b), &a.div_mod_floor(b).0, &a.div_mod_floor(b).1]);
            out.integers([&a.div_euclid(b), &a.rem_euclid(b), &a.div_rem_euclid(b).0, &a.div_rem_euclid(b).1]);
            out.integers([&a.div_ceil(b)]);
            out.naturals([&forms!(*x, *y, /, /=), &forms!(*x, *y, %, %=), &x.div_rem(y).0, &x.div_rem(y).1]);
            out.naturals([&x.div_floor(y), &x.mod_floor(y), &x.div_ceil(y)]);
            out.naturals([&x.next_multiple_of(y), &x.prev_multiple_of(y)]);
            out.plain(a.is_multiple_of(b));
            out.plain((a * b).is_multiple_of(b));
            out.plain((x * y).is_multiple_of(y));
        }
        "compare" => {
            out.texts([ordering(a.cmp(b)).to_string(), ordering(x.cmp(y)).to_string()]);
            out.texts([ordering(a.partial_cmp(b).unwrap()).to_string()]);
            for is in [a == b, x == y, a < b, a <= b, x > y, x >= y, a == &a.clone(), a == &-a] {
                out.plain(is);
            }
            out.integers([a.max(b), a.min(b)]);
        }
        "logic" => {
            out.integers([&forms!(*a, *b, &, &=), &forms!(*a, *b, |, |=), &forms!(*a, *b, ^, ^=), &!a, &!a.clone()]);
            out.naturals([&forms!(*x, *y, &, &=), &forms!(*x, *y, |, |=), &forms!(*x, *y, ^, ^=)]);
        }
        "shift" => {
            let (mut up, mut down) = (a.clone(), a.clone());
            up <<= n;
            down >>= n;
            assert!(up == a << n as u16 && up == a.clone() << n as i32 && down == a >> n as i64);
            out.integers([&(a << n), &(a >> n), &up, &down]);
            let (mut up, mut down) = (x.clone(), x.clone());
            up <<= n as usize;
            down >>= n as usize;
            assert!(up == x << n as u16 && up == x.clone() << n as i32 && down == x >> n as i64);
            out.naturals([&(x << n), &(x >> n), &up, &down]);
        }
        "bit" => {
            out.plain(a.bit(n));
            out.plain(x.bit(n));
            for value in [false, true] {
                let (mut integer, mut number) = (a.clone(), x.clone());
                integer.set_bit(n, value);
                number.set_bit(n, value);
                out.integers([&integer]);
                out.naturals([&number]);
            }
        }
        "look" => {
            out.plain(a.bits());
            out.plain(x.count_ones());
            out.plain(x.trailing_ones());
            out.maybe(a.trailing_zeros());
            out.maybe(x.trailing_zeros());
            for is in [a.is_zero(), a.is_one(), a.is_even(), a.is_odd(), a.is_negative(), a.is_positive()] {
                out.plain(is);
            }
            for is in [x.is_zero(), x.is_one(), x.is_even(), x.is_odd()] {
                out.plain(is);
            }
            out.integers([&a.abs(), &a.signum(), &BigInt::from(x.clone()), &x.to_bigint().unwrap()]);
            out.maybe_natural(a.to_biguint());
            out.maybe_natural(BigUint::try_from(a).ok());
        }
        "pow" => {
            out.integers([&a.pow(n as u32)]);
            out.naturals([&x.pow(n as u32)]);
        }
        "modpow" => {
            out.naturals([&x.modpow(y, z)]);
            out.integers([&a.modpow(&BigInt::from(y.clone()), c)]);
        }
        "modinv" => {
            out.maybe_natural(x.modinv(y));
            out.maybe_integer(a.modinv(b));
        }
        "root" => {
            out.naturals([&x.sqrt()]);
            out.integers([&BigInt::from(x.clone()).sqrt()]);
        }
        "divisor" => {
            out.integers([&a.gcd(b), &a.lcm(b)]);
            out.naturals([&x.gcd(y), &x.lcm(y)]);
        }
        "text" => {
            let radix = n as u32;
            out.texts([a.to_string(), x.to_string(), a.to_str_radix(radix), x.to_str_radix(radix)]);
            out.texts([format!("{a:?}"), format!("{x:?}"), format!("{a:x}"), format!("{x:X}"), format!("{a:o}")]);
            out.texts([format!("{a:b}"), format!("{x:#x}"), format!("{a:#X}"), format!("{a:#b}"), format!("{x:#o}")]);
            out.texts([format!("{a:+}"), format!("{a:_>30}"), format!("{x:_<30}"), format!("{a:020}"),
                format!("{x:#030x}")]);
        }
        "parse" => {
            let radix = n as u32;
            out.maybe_integer(BigInt::parse_bytes(text.as_bytes(), radix));
            out.maybe_natural(BigUint::parse_bytes(text.as_bytes(), radix));
            match BigInt::from_str_radix(text, radix) {
                Ok(number) => out.integers([&number]),
                Err(error) => out.texts([error.to_string().replace(' ', "_")]),
            }
            match text.parse::<BigUint>() {
                Ok(number) => out.naturals([&number]),
                Err(error) => out.texts([error.to_string().replace(' ', "_")]),
            }
            out.maybe_integer(text.parse::<BigInt>().ok());
        }
        "radix" => {
            let radix = n as u32;
            let (sign, high) = a.to_radix_be(radix);
            let low = x.to_radix_le(radix);
            out.texts([hex(&high), hex(&low), hex(&x.to_radix_be(radix)), hex(&a.to_radix_le(radix).1)]);
            out.maybe_integer(BigInt::from_radix_be(sign, &high, radix));
            out.maybe_natural(BigUint::from_radix_le(&low, radix));
            let bytes = y.to_bytes_le();
            out.maybe_natural(BigUint::from_radix_be(&bytes, radix));
            out.maybe_integer(BigInt::from_radix_le(Sign::Minus, &bytes, radix));
        }
        "bytes" => {
            let (sign, high) = a.to_bytes_be();
            let low = x.to_bytes_le();
            out.texts([hex(&high), hex(&low), hex(&a.to_bytes_le().1)]);
            out.integers([&BigInt::from_bytes_be(sign, &high), &BigInt::from_bytes_le(Sign::Minus, &low)]);
            out.naturals([&BigUint::from_bytes_be(&low), &BigUint::from_bytes_le(&high)]);
            let (halves, digits) = (x.to_u32_digits(), x.to_u64_digits());
            out.naturals([&BigUint::new(halves.clone()), &BigUint::from_slice(&halves)]);
            out.integers([&BigInt::new(Sign::Minus, a.to_u32_digits().1), &BigInt::from_slice(sign, &halves)]);
            for digit in halves {
                out.plain(digit);
            }
            for digit in digits {
                out.plain(digit);
            }
            assert!(a.to_u64_digits() == (sign, x.to_u64_digits()));
        }
        "small" => {
            let m = n | 1;
            let integer = if a.is_zero() { BigInt::one() } else { a.clone() };
            let number = integer.magnitude();
            let some = y + &BigUint::from(u64::MAX);
            for one in small_forms!(i64, BigInt, integer, m as i64, [+ += - -= * *= / /= % %=]) {
                out.integers([&one]);
            }
            for one in small_forms!(u64, BigInt, integer, m, [+ += - -= * *= / /= % %=]) {
                out.integers([&one]);
            }
            for one in small_forms!(i32, BigInt, integer, m as i32, [+ += - -= * *= / /= % %=]) {
                out.integers([&one]);
            }
            for one in small_forms!(i8, BigInt, integer, m as i8, [+ += - -= * *= / /= % %=]) {
                out.integers([&one]);
            }
            for one in small_forms!(u64, BigUint, *number, m, [+ += * *= / /= % %=]) {
                out.naturals([&one]);
            }
            for one in small_forms!(u32, BigUint, *number, m as u32, [+ += * *= / /= % %=]) {
                out.naturals([&one]);
            }
            for one in small_forms!(u8, BigUint, *number, m as u8, [+ += * *= / /= % %=]) {
                out.naturals([&one]);
            }
            let mut less = some.clone();
            less -= m;
            out.naturals([&less, &(&some - m as u32), &(u64::MAX - BigUint::from(m)), &(some - m as u16)]);
        }
        "convert" => {
            out.maybe(a.to_u8());
            out.maybe(a.to_i16());
            out.maybe(a.to_u32());
            out.maybe(a.to_i64());
            out.maybe(a.to_u64());
            out.maybe(a.to_i128());
            out.maybe(a.to_u128());
            out.maybe(a.to_usize());
            out.maybe(x.to_u8());
            out.maybe(x.to_i32());
            out.maybe(x.to_i64());
            out.maybe(x.to_u64());
            out.maybe(x.to_i128());
            out.maybe(x.to_u128());
            out.maybe(i64::try_from(a).ok());
            out.maybe(u32::try_from(a).ok());
            out.maybe(i8::try_from(x).ok());
            out.maybe(u64::try_from(x).ok());
            out.maybe(u128::try_from(a.clone()).ok());
            out.integers([&BigInt::from(n), &BigInt::from(n as i64), &BigInt::from(n as i8), &BigInt::from(n as u16)]);
            out.integers([&BigInt::from(n as i64 as i128 * i64::MAX as i128), &BigInt::from(n % 2 == 1)]);
            out.naturals([&BigUint::from(n), &BigUint::from(n as u8), &BigUint::from(n as u128 * u64::MAX as u128)]);
            out.maybe_natural(BigUint::try_from(n as i64).ok());
        }
        _ => return None,
    }
    Some(out.0)
}
