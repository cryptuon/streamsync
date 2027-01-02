//! Checks for values that are formatted into SQL text.
//!
//! TODO(#6): pass these as bound parameters once DuckDB is linked.

use anyhow::{bail, Result};

fn base58_of_len(value: &str, len: usize, what: &str) -> Result<()> {
    match bs58::decode(value).into_vec() {
        Ok(bytes) if bytes.len() == len => Ok(()),
        _ => bail!("invalid {what}: expected {len} base58-encoded bytes"),
    }
}

/// A transaction signature (64 bytes).
pub(crate) fn signature(value: &str) -> Result<()> {
    base58_of_len(value, 64, "signature")
}

/// An account or program address (32 bytes).
pub(crate) fn pubkey(value: &str) -> Result<()> {
    base58_of_len(value, 32, "public key")
}
