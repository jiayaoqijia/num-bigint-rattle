---
name: num-bigint-rattle
description: "Use num-bigint-rattle, proved integers of any size for Rattle: `BigUint` and `BigInt` with arithmetic, powers modulo a number, roots, common divisors, bits and text in any base. Use when Rattle code (.rt files) needs numbers beyond 128 bits or sums that can't overflow, when porting Rust code that uses the `num-bigint` crate, or when a proof has to say what such a number is."
license: GPL-3.0-only
---

# num-bigint-rattle

A `BigUint` is a natural number and a `BigInt` an integer, with as many digits as they take. Their contracts are proved
and speak of plain numbers, so your own proofs can build on them.

**Don't use it for secret keys.** Nothing here takes constant time.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `num-bigint-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/num-bigint-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "num_bigint_rattle")
   local_path_override(module_name = "num_bigint_rattle", path = "../num-bigint-rattle")
   ```

3. Add `"@num_bigint_rattle//num_bigint"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use num_bigint::{BigInt, BigUint};

let a: BigUint = "340282366920938463463374607431768211507".parse().unwrap();
let b = BigUint::from_bytes_be(&[0x12, 0x34, 0x56]);
let quotient = &a / &b;                 // references keep both numbers, and `a / b` uses them up
let (same, rest) = a.div_rem(&b);       // both at once; panics if `b` is 0
let next = &a + 1u32;                   // integers of up to 64 bits need no conversion
let hex = format!("{next:#x}");         // also {}, {:X}, {:o}, {:b} and to_str_radix(36)
let power = b.modpow(&next, &a);        // b^next % a
let inverse = b.modinv(&a);             // None if they have a common divisor
let small = rest.to_u64();              // None if it doesn't fit
let c = -BigInt::from(a.clone());
let down = c.div_floor(&BigInt::from(b));
```

- **A `BigUint` can't be negative.** `a - b` panics if `b` is larger. Use `checked_sub`, compare first, or take
  `BigInt`.
- **Each division has its rounding.** For `BigInt`, `/` and `%` round toward 0, `div_floor`, `mod_floor` and `>>` round
  down, and `div_euclid` and `rem_euclid` leave a rest from 0 up.
- **It panics** for a division by 0, also in `modpow` and `modinv`, for a shift by a negative number, for a base outside
  2 to 36 (2 to 256 in `to_radix_le` and the like), for `sqrt` of a negative number and for `modpow` with a negative
  exponent.
- **No `use` of traits**: `zero`, `one`, `to_u64`, `div_floor`, `gcd` and `abs` are methods of the types. In Rust they
  come from `num-traits` and `num-integer`.
- **Missing**: `nth_root`, `cbrt`, `extended_gcd`, floats, operators with `u128` and `i128`, `Sum`, `Product` and
  `serde`.
- **`modinv` modulo 1 is 0.** Version 0.4.8 of the Rust crate gives 1 for a negative number.

## Prove with it

A contract sees a `BigUint` as an `ℕ` and a `BigInt` as a `ℤ`. Words that aren't built in are in
[`num_bigint/specs/Lib.antt`](../../num_bigint/specs/Lib.antt). Bring the ones that you need into your own
`specs/Lib.antt` with `pub from Rattle.num_bigint.specs use div_floor`, and write `specs.div_floor` in a contract.

| Call | What it ensures |
|:--|:--|
| `&a + &b`, `&a * 3u32` | `result ≡ a.now + b.now`, `result ≡ a.now * 3` |
| `a -= &b` for `BigUint` | `b.now ≤ a.old` and `a.new ≡ a.old - b.now` |
| `a.div_rem(&b)` | `result.0 ≡ a.now / b.now` and `result.1 ≡ a.now % b.now` |
| `a.modpow(&e, &m)` | `result ≡ a.now ^ e.now % m.now` |
| `a.sqrt()` | `result * result ≤ a.now` and `a.now < (result + 1) * (result + 1)` |
| `x.div_floor(&y)` for `BigInt` | `result ≡ div_floor x.now y.now`, unless `y` is 0 |
| `x.magnitude()` | `result.now ≡ magnitude x.now` |
| `BigUint::from_bytes_be(&bytes)` | `result ≡ highest_first 256 bytes.now` |

The default tactic proves a loop over them from an invariant. These two are from [`example`](../../example):

```rattle
/// `1 * 2 * .. * n`
#[total]
pub fn factorial(n: u32) -> BigUint
    ensures { result ≡ specs.factorial n }
{
    let mut product = BigUint::one();
    let mut i = 0;
    while i < n {
        i += 1;
        product *= i;
    }
    product
}

/// The mean of the numbers, rounded down. No numbers have none.
#[total]
pub fn mean(numbers: &[i64]) -> Option<BigInt>
    ensures { numbers.now ≡ [] → result ≡ None }
    ensures { numbers.now ≢ [] → result ≡ Some (specs.div_floor (specs.sum numbers.now) (pos (length numbers.now))) }
{
    if numbers.is_empty() {
        return None;
    }
    let mut sum = BigInt::zero();
    for &number in numbers {
        sum += number;
    }
    Some(sum.div_floor(&BigInt::from(numbers.len())))
}
```

```antt
abbrev pub factorial : asked_for.factorial-given
factorial = record {
  loop-i = λ now. (now.i ≤ now.n) × (now.product ≡ specs.factorial now.i);
  loop-i-measure = λ now. now.n - now.i;
}

abbrev pub mean : asked_for.mean-given
mean = record {
  loop-number = λ now. now.sum +ℤ sum now.number-iterator ≡ sum now.numbers.now;
}
```

There are no bounds to carry along, since nothing overflows.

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
