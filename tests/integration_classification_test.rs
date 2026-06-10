use iso20022_payment_core::{Iso20022Error, MessageFamily, parse_document, validate_basic};

#[test]
fn parses_valid_pain_fixture() {
    let xml = include_str!("../fixtures/valid/pain.001.001.03.xml");

    let document = parse_document(xml).expect("pain fixture should parse");

    assert_eq!(document.family, MessageFamily::Pain);
    assert_eq!(document.message_type.full_name, "pain.001.001.03");
    assert_eq!(
        document.message_id.as_ref().map(|id| id.as_str()),
        Some("MSG-PAIN-001")
    );
}

#[test]
fn parses_valid_pacs_fixture() {
    let xml = include_str!("../fixtures/valid/pacs.008.001.08.xml");

    let document = parse_document(xml).expect("pacs fixture should parse");

    assert_eq!(document.family, MessageFamily::Pacs);
    assert_eq!(document.message_type.full_name, "pacs.008.001.08");
    assert_eq!(
        document.message_id.as_ref().map(|id| id.as_str()),
        Some("MSG-PACS-008")
    );
}

#[test]
fn parses_valid_camt_fixture() {
    let xml = include_str!("../fixtures/valid/camt.053.001.02.xml");

    let document = parse_document(xml).expect("camt fixture should parse");

    assert_eq!(document.family, MessageFamily::Camt);
    assert_eq!(document.message_type.full_name, "camt.053.001.02");
    assert_eq!(
        document.message_id.as_ref().map(|id| id.as_str()),
        Some("MSG-CAMT-053")
    );
}

#[test]
fn rejects_malformed_fixture() {
    let xml = include_str!("../fixtures/invalid/malformed.xml");

    let result = parse_document(xml);

    assert!(matches!(result, Err(Iso20022Error::XmlParse(_))));
}

#[test]
fn rejects_unknown_namespace_fixture() {
    let xml = include_str!("../fixtures/invalid/unknown_namespace.xml");

    let result = parse_document(xml);

    assert!(matches!(result, Err(Iso20022Error::InvalidNamespace(_))));
}

#[test]
fn validate_basic_reports_invalid_message_type_fixture() {
    let xml = include_str!("../fixtures/invalid/invalid_message_type.xml");

    let report = validate_basic(xml);

    assert!(!report.valid);
    assert_eq!(report.issues.len(), 1);
    assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
}
