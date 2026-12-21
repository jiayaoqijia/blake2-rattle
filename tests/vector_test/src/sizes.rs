// Copyright 2026 The blake2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The lengths of digests and tags without a name in the crate. tests/oracle has the same names for the Rust crate.

use blake2::{Blake2b, Blake2bMac};

pub type Blake2b160 = Blake2b<20>;
pub type Blake2b224 = Blake2b<28>;
pub type Blake2b384 = Blake2b<48>;
pub type Mac128 = Blake2bMac<16>;
pub type Mac160 = Blake2bMac<20>;
pub type Mac224 = Blake2bMac<28>;
pub type Mac256 = Blake2bMac<32>;
pub type Mac384 = Blake2bMac<48>;
