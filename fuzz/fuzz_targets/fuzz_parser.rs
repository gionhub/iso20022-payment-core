#![no_main]

use iso20022_payment_core::{parse_document, validate_basic};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(xml) = std::str::from_utf8(data) {
        let _ = parse_document(xml);
        let _ = validate_basic(xml);
    }
});
