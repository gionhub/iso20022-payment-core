pub mod classification;
pub mod error;
pub mod model;
pub mod parser;
pub mod report;
pub mod validator;

pub use error::{Iso20022Error, Result};
pub use model::{
    CommonFields, Iso20022Document, MessageFamily, MessageId, MessageType, MessageVersion,
    ParsedMessage,
};
pub use parser::Iso20022Parser;
pub use report::{Severity, ValidationIssue, ValidationReport};
pub use validator::Validator;

pub fn crate_name() -> &'static str {
    "iso20022-payment-core"
}

pub fn inspect(xml: &str) -> Result<ParsedMessage> {
    Validator::new().inspect(xml)
}

pub fn parse_document(xml: &str) -> Result<ParsedMessage> {
    inspect(xml)
}

pub fn validate_basic(xml: &str) -> ValidationReport {
    Validator::new().validate_basic(xml)
}

pub fn validate_full(xml: &str) -> ValidationReport {
    Validator::new().validate_full(xml)
}

#[cfg(test)]
mod tests {
    use super::{MessageFamily, crate_name, inspect, parse_document, validate_basic};

    const VALID_XML: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
    <BkToCstmrStmt>
        <GrpHdr>
            <MsgId>MSG-CAMT-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>1</NbOfTxs>
            <CtrlSum>100.00</CtrlSum>
        </GrpHdr>
    </BkToCstmrStmt>
</Document>
"#;

    #[test]
    fn crate_name_is_stable() {
        assert_eq!(crate_name(), "iso20022-payment-core");
    }

    #[test]
    fn inspect_returns_parsed_message_for_supported_message() {
        let parsed = inspect(VALID_XML).expect("valid ISO 20022 XML should inspect");

        assert_eq!(parsed.family, MessageFamily::Camt);
        assert_eq!(parsed.message_id(), Some("MSG-CAMT-001"));
        assert_eq!(parsed.message_type.full_name, "camt.053.001.02");
    }

    #[test]
    fn parse_document_returns_parsed_message_for_supported_message() {
        let parsed = parse_document(VALID_XML).expect("valid ISO 20022 XML should parse");

        assert_eq!(parsed.family, MessageFamily::Camt);
        assert_eq!(parsed.message_id(), Some("MSG-CAMT-001"));
        assert_eq!(parsed.message_type.full_name, "camt.053.001.02");
    }

    #[test]
    fn validate_basic_returns_valid_report_for_supported_message() {
        let report = validate_basic(VALID_XML);

        assert!(report.valid);
        assert_eq!(report.message_id.as_deref(), Some("MSG-CAMT-001"));
        assert_eq!(report.family.as_deref(), Some("camt"));
        assert_eq!(report.message_type.as_deref(), Some("camt.053.001.02"));
        assert!(report.error_count() == 0);
    }

    #[test]
    fn validate_basic_returns_invalid_report_for_bad_xml() {
        let report = validate_basic("<Document>");

        assert!(!report.valid);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
    }
}

#[cfg(feature = "observability")]
pub mod observability;
pub mod validation;

#[cfg(feature = "security")]
pub mod security;

#[cfg(feature = "xml_normalization")]
pub mod xml_normalization;
