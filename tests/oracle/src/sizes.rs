// Copyright 2026 The blake2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The lengths of digests and tags without a name in the crate, as in tests/vector_test/src/sizes.rs.

use blake2::digest::consts::{U16, U20, U28, U32, U48};
use blake2::{Blake2b, Blake2bMac};

pub type Blake2b160 = Blake2b<U20>;
pub type Blake2b224 = Blake2b<U28>;
pub type Blake2b384 = Blake2b<U48>;
pub type Mac128 = Blake2bMac<U16>;
pub type Mac160 = Blake2bMac<U20>;
pub type Mac224 = Blake2bMac<U28>;
pub type Mac256 = Blake2bMac<U32>;
pub type Mac384 = Blake2bMac<U48>;
