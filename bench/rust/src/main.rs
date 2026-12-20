// Copyright 2026 The num-bigint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

mod traits {
    pub use num_integer::{Integer, Roots};
}

fn main() {
    times::all();
}
