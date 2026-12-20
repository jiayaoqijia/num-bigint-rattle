# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `num-bigint`

Copyright (c) 2014 The Rust Project Developers, under the [MIT](licenses/num-bigint/LICENSE-MIT) or
[Apache-2.0](licenses/num-bigint/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `num_bigint/src` | The interface of version 0.4.8, in its `src`: the names, the signatures, what each function does, and the messages of its panics and errors |

Some of these functions belong to traits of `num-integer` and `num-traits` there, by the same authors and under the same
two licenses. The code inside is new.

`tests/oracle` and `bench/rust` depend on these crates, and `cargo` downloads them. No copy of them is in this
repository.

## Rattle's standard library

Its own loops over digits, in `library/core/src/num/elementary/nearest`, come with lemmas about the value of a list of
digits. Some lemmas in `digits/lemmas/Values.antt` state the same facts for digits of 64 bits. They were written anew.

## Algorithms

- Long division is algorithm D in D. E. Knuth, *The Art of Computer Programming*, volume 2, section 4.3.1.
- Multiplication by halves is by A. Karatsuba and Y. Ofman.
- Multiplication modulo an odd number is by P. L. Montgomery, "Modular multiplication without trial division".
- Division by an inverse is close to algorithm 4 in N. Möller and T. Granlund, "Improved division by invariant
  integers".

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
