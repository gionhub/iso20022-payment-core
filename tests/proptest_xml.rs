use iso20022_payment_core::{parse_document, validate_basic};
use proptest::prelude::*;

proptest! {
    #[test]
    fn parser_does_not_panic_for_arbitrary_input(input in prop::collection::vec(any::<char>(), 0..512).prop_map(|chars| chars.into_iter().collect::<String>())) {
        let _ = parse_document(&input);
    }

    #[test]
    fn validator_does_not_panic_for_arbitrary_input(input in prop::collection::vec(any::<char>(), 0..512).prop_map(|chars| chars.into_iter().collect::<String>())) {
        let _ = validate_basic(&input);
    }
}
