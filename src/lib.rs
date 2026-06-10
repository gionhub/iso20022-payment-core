//! iso20022-payment-core
//!
//! Core Rust crate for ISO 20022 payment message processing.
//!
//! Phase 00 only prepares the Rust project structure.
//! Domain logic starts in Phase 01.

/// Returns the crate name.
pub fn crate_name() -> &'static str {
    "iso20022-payment-core"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crate_name_is_available() {
        assert_eq!(crate_name(), "iso20022-payment-core");
    }
}
