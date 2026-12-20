# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function gives what its contract says.** A contract sees a `BigUint` as a natural number and a `BigInt` as an
integer, so this holds for numbers of every size. The contracts are in [`num_bigint/src`](num_bigint/src), and the
definitions that they use in [`num_bigint/specs`](num_bigint/specs). A few of these come from
[`digits/specs`](digits/specs): the number that some digits or a text write, and the bits of a number.

**They end, and panic only where the contract says so**: for a division by 0, a `BigUint` that would fall below 0, a
shift by a negative number, a base that isn't allowed, the root of a negative number and a power with a negative
exponent. Running out of memory isn't a panic, and ends the program.

**A number is kept in one way only.** There is no zero at the top of its digits, and 0 isn't negative. This is an
invariant of the types, so each function has to show that it leaves it true.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code, and none here has `unsafe` code. None sets `proved = False`, lists modules as `unproved`
  or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| What can an attacker learn from the time that a call takes? | Nothing is proved, and the time does depend on the numbers. So keep secret keys out of it |
| Are the digits wiped after use? | No. They stay in memory that has been freed |
| What does `Debug` print? | A test. The contract of `Display` says what it prints |
| Does it behave as the Rust crate does? | 200,000 cases give the same answers. None of them panics. The contracts say nothing of the crate |
| Can a program run out of memory? | Nothing. It ends the program, and the theorem allows that. Powers and shifts to the left can ask for a lot |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a fresh clone, but with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
