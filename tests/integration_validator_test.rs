use iso20022_payment_core::{MessageFamily, inspect, validate_basic};
use rust_decimal::Decimal;

const VALID_PAIN: &str = include_str!("../fixtures/valid/pain.001.001.03.xml");
const VALID_PACS: &str = include_str!("../fixtures/valid/pacs.008.001.08.xml");
const VALID_CAMT: &str = include_str!("../fixtures/valid/camt.053.001.02.xml");

const INVALID_MALFORMED: &str = include_str!("../fixtures/invalid/malformed.xml");
const INVALID_NAMESPACE: &str = include_str!("../fixtures/invalid/unknown_namespace.xml");
const INVALID_UNSUPPORTED: &str = include_str!("../fixtures/invalid/unsupported_message.xml");
const INVALID_MISSING_FIELDS: &str =
    include_str!("../fixtures/invalid/missing_required_fields.xml");
const INVALID_DATETIME: &str = include_str!("../fixtures/invalid/invalid_datetime.xml");
const INVALID_AMOUNT: &str = include_str!("../fixtures/invalid/invalid_amount.xml");
const INVALID_NB_OF_TXS: &str = include_str!("../fixtures/invalid/invalid_nb_of_txs.xml");
const ZERO_NB_OF_TXS: &str = include_str!("../fixtures/invalid/zero_nb_of_txs.xml");

#[test]
fn valid_pain_message_returns_valid_report() {
    let report = validate_basic(VALID_PAIN);

    assert!(report.valid);
    assert_eq!(report.message_id.as_deref(), Some("MSG-PAIN-001"));
    assert_eq!(report.family.as_deref(), Some("pain"));
    assert_eq!(report.message_type.as_deref(), Some("pain.001.001.03"));
}

#[test]
fn valid_pacs_message_returns_valid_report() {
    let report = validate_basic(VALID_PACS);

    assert!(report.valid);
    assert_eq!(report.message_id.as_deref(), Some("MSG-PACS-008"));
    assert_eq!(report.family.as_deref(), Some("pacs"));
    assert_eq!(report.message_type.as_deref(), Some("pacs.008.001.08"));
}

#[test]
fn valid_camt_message_returns_valid_report() {
    let report = validate_basic(VALID_CAMT);

    assert!(report.valid);
    assert_eq!(report.message_id.as_deref(), Some("MSG-CAMT-053"));
    assert_eq!(report.family.as_deref(), Some("camt"));
    assert_eq!(report.message_type.as_deref(), Some("camt.053.001.02"));
}

#[test]
fn inspect_extracts_common_fields_and_decimal_control_sum() {
    let parsed = inspect(VALID_PAIN).expect("valid message should inspect");

    assert_eq!(parsed.family, MessageFamily::Pain);
    assert_eq!(parsed.business_root.as_deref(), Some("CstmrCdtTrfInitn"));
    assert_eq!(parsed.common_fields.msg_id.as_deref(), Some("MSG-PAIN-001"));
    assert_eq!(
        parsed.common_fields.cre_dt_tm.as_deref(),
        Some("2026-06-10T15:30:00Z")
    );
    assert_eq!(parsed.common_fields.nb_of_txs.as_deref(), Some("2"));
    assert_eq!(parsed.common_fields.ctrl_sum.as_deref(), Some("1000.25"));
    assert_eq!(
        parsed.common_fields.ctrl_sum_decimal,
        Some(Decimal::new(100025, 2))
    );
    assert_eq!(
        parsed.common_fields.initiating_party.as_deref(),
        Some("ACME Payments")
    );
}

#[test]
fn malformed_xml_returns_accumulated_parse_error() {
    let report = validate_basic(INVALID_MALFORMED);

    assert!(!report.valid);
    assert_eq!(report.error_count(), 1);
    assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
}

#[test]
fn unknown_namespace_returns_invalid_report() {
    let report = validate_basic(INVALID_NAMESPACE);

    assert!(!report.valid);
    assert_eq!(report.error_count(), 1);
    assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
}

#[test]
fn unsupported_message_family_returns_invalid_report() {
    let report = validate_basic(INVALID_UNSUPPORTED);

    assert!(!report.valid);
    assert_eq!(report.error_count(), 1);
    assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
}

#[test]
fn missing_required_fields_are_accumulated() {
    let report = validate_basic(INVALID_MISSING_FIELDS);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "MISSING_MSG_ID")
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "MISSING_CRE_DT_TM")
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "MISSING_NB_OF_TXS")
    );
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "MISSING_CTRL_SUM")
    );
}

#[test]
fn invalid_datetime_is_reported() {
    let report = validate_basic(INVALID_DATETIME);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "INVALID_CRE_DT_TM")
    );
}

#[test]
fn invalid_amount_is_reported() {
    let report = validate_basic(INVALID_AMOUNT);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "INVALID_CTRL_SUM")
    );
}

#[test]
fn non_numeric_number_of_transactions_is_reported() {
    let report = validate_basic(INVALID_NB_OF_TXS);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "INVALID_NB_OF_TXS")
    );
}

#[test]
fn zero_number_of_transactions_is_reported() {
    let report = validate_basic(ZERO_NB_OF_TXS);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "INVALID_NB_OF_TXS")
    );
}

#[test]
fn empty_xml_returns_invalid_report() {
    let report = validate_basic("");

    assert!(!report.valid);
    assert_eq!(report.error_count(), 1);
    assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
}

#[test]
fn validation_report_serializes_to_json() {
    let report = validate_basic(VALID_PAIN);
    let json = serde_json::to_string(&report).expect("report should serialize");

    assert!(json.contains("MSG-PAIN-001"));
    assert!(json.contains("pain.001.001.03"));
    assert!(json.contains("\"valid\":true"));
}
