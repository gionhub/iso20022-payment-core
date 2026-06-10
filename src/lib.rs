pub mod classification;
pub mod error;
pub mod model;
pub mod report;

pub use classification::parse_document;
pub use error::{Iso20022Error, Result};
pub use model::{Iso20022Document, MessageFamily, MessageId, MessageType};
pub use report::{Severity, ValidationIssue, ValidationReport};

pub fn crate_name() -> &'static str {
    "iso20022-payment-core"
}

pub fn validate_basic(xml: &str) -> ValidationReport {
    match parse_document(xml) {
        Ok(document) => ValidationReport::valid(
            document.message_id.map(|message_id| message_id.0),
            Some(document.family.as_str().to_string()),
            Some(document.message_type.full_name),
        ),
        Err(error) => ValidationReport::invalid(ValidationIssue::error(
            "ISO20022_BASIC_VALIDATION_ERROR",
            error.to_string(),
            Some("/Document".to_string()),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{crate_name, validate_basic};

    const VALID_XML: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
    <BkToCstmrStmt>
        <GrpHdr>
            <MsgId>MSG-CAMT-001</MsgId>
        </GrpHdr>
    </BkToCstmrStmt>
</Document>
"#;

    #[test]
    fn crate_name_is_stable() {
        assert_eq!(crate_name(), "iso20022-payment-core");
    }

    #[test]
    fn validate_basic_returns_valid_report_for_supported_message() {
        let report = validate_basic(VALID_XML);

        assert!(report.valid);
        assert_eq!(report.message_id.as_deref(), Some("MSG-CAMT-001"));
        assert_eq!(report.family.as_deref(), Some("camt"));
        assert_eq!(report.message_type.as_deref(), Some("camt.053.001.02"));
        assert!(report.issues.is_empty());
    }

    #[test]
    fn validate_basic_returns_invalid_report_for_bad_xml() {
        let report = validate_basic("<Document>");

        assert!(!report.valid);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
    }
}
