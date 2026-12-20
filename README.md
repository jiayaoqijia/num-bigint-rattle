<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">num-bigint-rattle</h1>

<p align="center">
  <strong>Integers of any size, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-num/num-bigint"><code>num-bigint</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20num--bigint%200.4.8-200%2C000%20cases-blue" alt="tested against num-bigint 0.4.8: 200,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-num/num-bigint"><img src="https://img.shields.io/badge/port%20of-num--bigint-dea584?logo=rust&amp;logoColor=white" alt="port of: num-bigint" /></a>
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
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.
>
> **Don't use it for secret keys.** Nothing here takes constant time: how long a call runs depends on the numbers, so
> an attacker who can measure that may learn them. The same holds for the Rust crate, whose documentation doesn't
> mention it.

A `BigUint` is a natural number, and a `BigInt` is an integer, each with as many digits as it takes. So a sum or a
product never overflows. They are a good fit for exact arithmetic, for powers modulo a number, and for numbers that
come as long texts.

```rust
use num_bigint::{BigInt, BigUint};

let a: BigUint = "340282366920938463463374607431768211507".parse().unwrap();
let b = BigUint::from_bytes_be(&[0x12, 0x34, 0x56]);
println!("{} and {} left", &a / &b, &a % &b);

// `a` is prime, so this is 1.
assert!(b.modpow(&(&a - 1u32), &a).is_one());
let inverse = b.modinv(&a).unwrap();
assert!((&b * &inverse % &a).is_one());

// `/` rounds toward 0, and `>>` rounds down.
let c = -BigInt::from(a.clone());
assert!((&c >> 1) == &c / 2 - 1);
```

| Claim | Basis |
|:--|:--|
| Each function gives what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for all numbers |
| It gives the same results as the Rust crate, in 200,000 cases | **Tested** |
| At 2,048 bits it is faster than the Rust crate in 13 of 16 benchmarks. At 64 bits it is slower in 9 of 16, by up to 70% | **Measured**, on one machine |

**Related work.** Others have written big integers in Rattle too.
[jattle](https://github.com/crutcher/jattle/tree/a5c3c0dd9e9377d522d35fe4b86f53e75ce4307d/crates) has proved natural
numbers of any size, and a proved signed type that doesn't divide yet. It multiplies by long multiplication, and
divides one bit at a time.
[rattle-libs](https://github.com/johnpyp/rattle-libs/tree/e5e4f1ad5a638eefd3b581063ae24d91573d05be/lib/bigint) has a
`BigInt` without proofs. The proved Ethereum machine
[evm-rattle](https://github.com/joshuaTTL/evm-rattle/tree/1d129db617c9990e59bea24f4829e3adf5fc7452) calculates with
256 bits, and
[Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/tree/3527d4f10bc48b5024f413d5d74911910d9c6e9a)
and others have numbers of a fixed size for cryptography. This one follows the interface of `num-bigint`.

## Features

- **Contracts without digits**: what `&a * &b` promises is `result ≡ a * b`, for natural numbers and for integers. A
  caller never sees how a number is kept.
- **The fast algorithms, proved**: Karatsuba's multiplication, Knuth's long division, Montgomery's multiplication for
  powers modulo an odd number, and division by an inverse.
- **Both types**, with all operators, between numbers and with the machine's integers.
- **Text in the bases 2 to 36**, digits in the bases 2 to 256, and bytes.
- **Every panic is in a contract**, such as the one for a division by 0 and for a `BigUint` that would fall below 0.
- **No `unsafe`**, and nothing beyond Rattle's standard library.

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

# This repository, beside it
git clone https://github.com/jiayaoqijia/num-bigint-rattle.git
cd num-bigint-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- 200000 > ../vectors/crate.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/crate.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs took about four minutes more, on a busy machine with 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "num_bigint_rattle")
local_path_override(module_name = "num_bigint_rattle", path = "../num-bigint-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@num_bigint_rattle//num_bigint",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `BigUint` as a
natural number and a `BigInt` as an integer. This one, from [`num_bigint/src/powers.rt`](num_bigint/src/powers.rt), is
typical:

```rust
pub fn modpow(&self, exponent: &BigUint, modulus: &BigUint) -> BigUint
    ensures { (0 < modulus.now) × (result ≡ self.now ^ exponent.now % modulus.now) }
    panics_only_if { modulus.now ≡ 0 }
```

Where a word needs a definition, it is in [`num_bigint/specs/Lib.antt`](num_bigint/specs/Lib.antt), such as this one for
`div_floor`. `floor_div` is Rattle's, and divides by a natural number:

```antt
-- A quotient that is rounded down, and what it leaves. The second divisor of `floor_div` is never negative, so the
-- sign of `b` goes to `a`.
div_floor : ℤ → ℤ → ℤ
div_floor a b = floor_div (a *ℤ int.signum b) (magnitude b)
```

```mermaid
flowchart LR
    src["<b>num_bigint/src</b> and <b>digits/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>proofs</b> and <b>lemmas</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

- **What each function gives**, for numbers of every size. `+ - * / %`, the shifts, `pow` and `modpow` have the formula
  itself as their contract.
- **How it rounds.** For `BigInt`, `/` and `%` round toward 0, `div_floor`, `mod_floor` and `>>` round down, `div_ceil`
  rounds up, and `div_euclid` leaves a rest that is never negative. `sqrt` gives the largest number whose square isn't
  above the given one.
- **`gcd` and `modinv`.** `gcd` is the greatest common divisor, and `modinv` gives the inverse below the modulus, and
  `None` only if there is none.
- **Bits.** `& | ^ !` and `bit` see a negative `BigInt` in two's complement, with no end of ones.
- **What is read and shown.** `parse` gives the number that a text writes, and an error only if it writes none.
  `to_str_radix`, `{}`, `{:x}`, `{:X}`, `{:o}` and `{:b}` give the digits of the number, with the highest first.
- **When it may panic**: only in the cases that the contract names. They follow those of the Rust crate.
- **`==`, `<` and `hash` agree.** A number is kept in one way only, with no zero at the top and no negative 0.
- **Memory safety, and that every call ends.**

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`num_bigint/src`](num_bigint/src), and the definitions in
  [`num_bigint/specs`](num_bigint/specs). Those of `digits` only serve the proofs, apart from the few words that
  `num_bigint/specs` takes from [`digits/specs`](digits/specs).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, nor about what an attacker can learn from that. A program can
still end because it has no stack or heap left, as it does after `BigUint::one() << u64::MAX`.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

[RustSec](https://rustsec.org) lists no advisory for `num-bigint`. GitHub has one,
[GHSA-v935-pqmr-g8v9](https://github.com/rust-num/num-bigint/security/advisories/GHSA-v935-pqmr-g8v9): in the versions
0.4.1 and 0.4.2, a multiplication could panic. Version 0.4.7 brought a faster division that could panic as well. It
was yanked, and [0.4.8](https://github.com/rust-num/num-bigint/pull/349) fixed it. Here the build refuses a
multiplication that may panic, and a division that does so for anything but 0.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `num_bigint`, the two types | 1,878 | 579 | 1,628 |
| `digits`, the loops below them | 1,059 | 482 | 5,622 |

The loops take most of the proofs, with about five lines for each line of code. A large part says where a digit
stands and what it is worth, after each step of a loop that changes one. A reader can skip the proofs, since the build
checks them. The contracts of `num_bigint` have to be read.

## Design

A number is a `Vec` of digits in base 2^64, with the lowest first and no zero at the top. A `BigInt` adds a flag for
negative numbers. [`digits`](digits) has the loops, and its contracts speak of the value of a slice of digits.
[`num_bigint`](num_bigint) has the types, and no contract of its public functions speaks of digits, apart from those
that give or take them.

Each operation takes the algorithm that fits the size:

```mermaid
flowchart TB
    mul["<b>a * b</b>"] -- "shorter one below 32 digits" --> rows["long multiplication"]
    mul -- "both longer" --> kara["Karatsuba:<br/>three products of halves"]
    div["<b>a / b</b>"] -- "b has one digit" --> inv["multiply by an inverse of b"]
    div -- "b has more" --> knuth["Knuth's algorithm D:<br/>guess a digit, and correct it"]
    pow["<b>modpow</b>"] -- "odd modulus" --> mont["Montgomery,<br/>a few bits at a time"]
    pow -- "even modulus" --> plain["square and divide,<br/>a bit at a time"]
    classDef ask fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef way fill:#f8f9fa,stroke:#868e96,color:#1b1b1b
    class mul,div,pow ask
    class rows,kara,inv,knuth,mont,plain way
```

The proof of the long division shows that a guessed digit is never too small. One that is too large is put right by
adding the divisor back, and the proof shows that this ends with the right digit. So it doesn't need Knuth's bound of
two corrections.

## API

| Part | Available |
|:--|:--|
| Create | `zero`, `one`, `ZERO`, `new`, `from_slice`, `assign_from_slice`, `set_zero`, `set_one`, `From` and `TryFrom` the machine's integers, `From<bool>`, `Default`, `Clone` |
| Calculate | `+ - * / %` and `+= -= *= /= %=` with numbers, references, and integers of up to 64 bits, `-x`, `pow`, `modpow`, `modinv`, `sqrt`, `gcd`, `lcm` |
| Without a panic | `checked_add`, `checked_sub`, `checked_mul`, `checked_div` |
| Divide | `div_rem`, `div_floor`, `mod_floor`, `div_mod_floor`, `div_ceil`, `div_euclid`, `rem_euclid`, `div_rem_euclid`, `is_multiple_of`, `next_multiple_of`, `prev_multiple_of` |
| Bits | `& \| ^ !`, `<<`, `>>`, `bits`, `bit`, `set_bit`, `count_ones`, `trailing_zeros`, `trailing_ones`, `is_even`, `is_odd` |
| Compare | `==`, `<`, `Ord`, `Hash`, `is_zero`, `is_one`, `is_positive`, `is_negative` |
| Sign | `Sign`, `sign`, `magnitude`, `from_biguint`, `into_parts`, `abs`, `signum`, `abs_sub`, `to_bigint`, `to_biguint`, `into_biguint` |
| Text | `FromStr`, `from_str_radix`, `parse_bytes`, `to_str_radix`, `Display`, `Debug`, `{:x}`, `{:X}`, `{:o}`, `{:b}` |
| Digits and bytes | `from_bytes_le`, `from_bytes_be`, `to_bytes_le`, `to_bytes_be`, `from_radix_le`, `from_radix_be`, `to_radix_le`, `to_radix_be`, `to_u32_digits`, `to_u64_digits` |
| To the machine's integers | `to_u8` to `to_u128`, `to_i8` to `to_i128`, `to_usize`, `to_isize`, `TryFrom` |

Signs, `-x`, `!`, `div_euclid` and `div_mod_floor` are for `BigInt` only, and `count_ones`,
`trailing_ones`, `next_multiple_of` and `prev_multiple_of` for `BigUint` only.

### What is missing

- `nth_root` and `cbrt`, `extended_gcd` and `gcd_lcm`.
- `to_signed_bytes_le`, `from_signed_bytes_le` and the same with `be`, `iter_u32_digits`, `iter_u64_digits` and
  `new_const`.
- Conversions from and to floats.
- Operators with `u128` and `i128`, and with references to the machine's integers.
- `next_multiple_of` and `prev_multiple_of` of `BigInt`. `BigUint` has no `div_euclid`, which would be the same as `/`.
- `Sum` and `Product`.
- The traits of `num-traits` and `num-integer`. Methods such as `zero`, `to_u64`, `div_floor` and `gcd` belong to the
  types themselves here, so they need no `use`.
- The optional features `rand`, `serde`, `quickcheck` and `arbitrary`.
- The algorithms for very large numbers: Toom-Cook multiplication, and the division of Burnikel and Ziegler.

Two things differ:

- **`modinv` gives 0 modulo 1.** The documentation of the Rust crate promises a result from 0 to below the modulus, and
  this is what happens here. Version 0.4.8 gives 1 for a negative `BigInt` and the modulus 1, and -1 for a positive one
  and the modulus -1.
- **`ParseBigIntError` is an `enum`** with the two cases, `Empty` and `InvalidDigit`. In the Rust crate it is a `struct`
  that shows the same two messages.

## Use it with an AI model

[`skills/num-bigint-rattle`](skills/num-bigint-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each method
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/num-bigint-rattle
/plugin install num-bigint-rattle@num-bigint-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/num-bigint-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Add up these prices as BigInt, and prove that the total is their sum.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`num_bigint/src`](num_bigint/src) | `BigUint` and `BigInt`, with their contracts |
| [`num_bigint/specs`](num_bigint/specs) | The words that the contracts use |
| [`digits`](digits) | The loops over digits, a library of its own |
| `lemmas`, `proofs` | In both folders: facts about numbers, and the proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 200,000 random calls, and compares each answer with that of the Rust crate 0.4.8. This is
the version that most programs use. By its release notes, 0.5.1 differs only in the optional random numbers. The
numbers have up to 5,000 bits, and a few up to 12,000. Many are next to a power of 2, or have long runs of the same
bit, since that is where carries and guesses go wrong. The calls cover every row of the table above. `Hash`,
`Default`, a few small functions and `modinv` modulo 1 and -1 have a test of their own. No call in these runs panics.
The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Forty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- a sum loses the carry between two digits, or stops carrying after the shorter number
- a digit is taken away from a smaller number, without a panic
- a comparison leaves out the digits that only one number has, and a zero at the top of a number is kept
- Karatsuba's product in the middle has the wrong sign, and long multiplication loses the top digit of a row
- in long division, the guessed digit can be 1 too small, the highest guess is 1 too small, a guess that was too large
  goes down by 2, and the rest isn't shifted back
- the inverse of a divisor is 1 too large, and a second correction of its quotient counts twice
- Montgomery's multiplication forgets the top bit of a sum, has the wrong sign in its inverse, or is taken for an even
  modulus, and a power takes the wrong row of its table, or reads only the lowest bits of its exponent
- the root starts too low, or stops a step too early
- `gcd` takes the larger power of 2, `modinv` gives the negative inverse, and `modinv` modulo 1 is 1
- `div_ceil` rounds down, `div_floor` rounds toward 0, and `div_rem_euclid` goes on when nothing is left
- a sum has the sign of the smaller number, and 0 can be negative
- `%` has the sign of the divisor, and the sign of a power goes by the rest modulo 3
- `>>` of a negative number rounds toward 0, `bit` looks at its magnitude, and `&` of two of them isn't negative
- a shift carries a bit too many, and `bits` looks at the lowest digit
- negative numbers are in the wrong order, and the hash leaves out the sign
- text: a group of digits or a larger part loses its zeros, 10^19 counts for 20 digits, the base counts as a digit,
  text that starts with `_` is 0, `Z` is no digit, `-0` gives a negative 0, and `{:X}` and `{:x}` mix up small and
  capital letters
- `from_radix_le` takes base 256 for every other, and 0 is written as the byte 1

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. A refusal counts here
only if a goal of a contract stayed open, or if a proof failed over a value.

</details>

## Benchmarks

Nanoseconds for numbers of 256 and of 2,048 bits. The lower the better. `a` and `b` are random, and `c` is twice as
long. `Rust` is `num-bigint` 0.4.8, compiled by rustc 1.97 with LTO. The last column of each half is the same for a
processor with AVX2, which a Rattle program always needs.

| | 256 bits | Rust | Rust, AVX2 | 2,048 bits | Rust | Rust, AVX2 |
|:--|--:|--:|--:|--:|--:|--:|
| `&a + &b` | **24.7** | 82.9 | 81.2 | **43.6** | 143.9 | 145.5 |
| `&a + &b`, signs differ | **30.4** | 37.6 | 38.4 | **50.0** | 56.9 | 59.8 |
| `c.clone()`, `+= &b`, `-= &b` | 39.1 | **36.1** | 37.5 | **76.7** | 85.0 | 86.6 |
| `a.cmp(&b)` | 4.8 | **3.5** | 4.1 | 4.8 | **3.5** | 4.1 |
| `&a * &b` | 101.4 | 89.9 | **85.1** | **1,296** | 1,440 | 1,439 |
| `&c / &b` | **238.9** | 296.7 | 300.2 | **2,143** | 3,554 | 3,558 |
| `&a % n`, a `u64` | **95.0** | 145.8 | 143.2 | **314.3** | 1,059 | 1,074 |
| `&a << 13` | **27.0** | 79.5 | 81.1 | **52.3** | 143.0 | 130.8 |
| `a.sqrt()` | 995.3 | **759.7** | 773.7 | **4,384** | 6,487 | 6,662 |
| `a.gcd(&b)` | **3,625** | 6,634 | 6,687 | 75,821 | **74,547** | 79,484 |
| `a.modinv(&b)` | **28,156** | 55,780 | 56,364 | **361,842** | 798,071 | 817,300 |
| `a.modpow(&b, &b)`, `b` odd | **25,005** | 40,585 | 42,396 | **6,101,039** | 6,730,075 | 6,770,464 |
| `a.to_string()` | **546.9** | 606.6 | 632.2 | **6,651** | 10,367 | 10,228 |
| `text.parse()` | 331.1 | 260.4 | **259.2** | 2,783 | 2,198 | **2,173** |
| `a.to_bytes_be()` | **35.1** | 60.4 | 56.4 | **97.4** | 273.3 | 235.2 |
| `from_bytes_be(&bytes)` | 56.9 | 57.5 | **56.1** | **61.0** | 169.7 | 112.3 |

<details>
<summary>The same for 64 and for 32,768 bits</summary>

| | 64 bits | Rust | Rust, AVX2 | 32,768 bits | Rust | Rust, AVX2 |
|:--|--:|--:|--:|--:|--:|--:|
| `&a + &b` | **22.7** | 31.3 | 31.2 | **389.9** | 566.9 | 609.4 |
| `&a + &b`, signs differ | 28.7 | 17.7 | **16.9** | **400.8** | 537.8 | 551.4 |
| `c.clone()`, `+= &b`, `-= &b` | 33.7 | **32.9** | 36.0 | **757.9** | 1,018 | 1,022 |
| `a.cmp(&b)` | 4.8 | **3.5** | 4.1 | 4.8 | **3.4** | 4.1 |
| `&a * &b` | 43.5 | 31.0 | **30.7** | **124,015** | 136,204 | 134,669 |
| `&c / &b` | 92.5 | **77.0** | 78.9 | 365,654 | **294,870** | 295,776 |
| `&a % n`, a `u64` | 38.7 | 28.3 | **26.9** | **4,243** | 16,807 | 17,116 |
| `&a << 13` | **24.8** | 34.0 | 34.3 | 430.7 | 423.6 | **269.5** |
| `a.sqrt()` | 29.2 | **20.4** | 20.7 | **362,849** | 569,402 | 570,002 |
| `a.gcd(&b)` | **723.0** | 1,354 | 1,382 | 8,506,046 | 10,066,044 | **7,132,006** |
| `a.modinv(&b)` | **3,972** | 4,203 | 4,200 |  |  |  |
| `a.modpow(&b, &b)`, `b` odd | **3,305** | 4,972 | 5,426 |  |  |  |
| `a.to_string()` | 153.2 | 121.7 | **117.0** | **356,657** | 421,026 | 420,330 |
| `text.parse()` | 102.8 | 104.9 | **99.0** | 157,304 | **156,878** | 157,072 |
| `a.to_bytes_be()` | **21.0** | 40.9 | 38.8 | **912.0** | 4,101 | 3,366 |
| `from_bytes_be(&bytes)` | **44.8** | 48.2 | 51.0 | **294.1** | 2,402 | 1,221 |

</details>

These are the best of 175 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. It
is slower in these cases:

- **Numbers of 64 bits.** More than half of the rows take longer than in the Rust crate, by up to 70%. There the crate
  keeps numbers of one digit without memory of their own. So use `u128` while your numbers fit.
- **Reading text** up to 2,048 bits, by about 28%, and the root and the product of numbers of 256 bits, by 31% and 19%.
- **Division of very long numbers.** At 32,768 bits the crate has a faster algorithm, and this one takes 24% longer.
  With AVX2, its `gcd` and its shift are faster there too.

`bazel run //bench` runs it here, and `cargo run --release` in `bench/rust` times the same source, with
`RUSTFLAGS="-C target-feature=+avx2"` for the last column.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit.

### Can I use it for RSA or other cryptography?

Not with secret numbers. The results are right, but the time that a call takes depends on the numbers. The digits also
stay in memory after use. To check a signature, where every number is public, neither matters.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `num_bigint/src` and the definitions in `num_bigint/specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //num_bigint:num_bigint.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/num-bigint-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

num-bigint-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`num-bigint`](https://github.com/rust-num/num-bigint), copyright (c) 2014 by the Rust Project
Developers, which is under the [MIT](licenses/num-bigint/LICENSE-MIT) or
[Apache-2.0](licenses/num-bigint/LICENSE-APACHE) license. Some method names come from
[`num-integer`](https://github.com/rust-num/num-integer) and [`num-traits`](https://github.com/rust-num/num-traits). The
authors of these crates have no part in this port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
