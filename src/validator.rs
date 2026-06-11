use crate::error::Result;
use crate::model::ParsedMessage;
use crate::parser::Iso20022Parser;
use crate::report::{ValidationIssue, ValidationReport};
use crate::validation::validate_message;
use chrono::DateTime;
use rust_decimal::Decimal;

#[derive(Debug, Clone, Copy, Default)]
pub struct Validator {
    parser: Iso20022Parser,
}

impl Validator {
    pub fn new() -> Self {
        Self {
            parser: Iso20022Parser::new(),
        }
    }

    pub fn inspect(&self, xml: &str) -> Result<ParsedMessage> {
        self.parser.parse(xml)
    }

    pub fn validate_basic(&self, xml: &str) -> ValidationReport {
        match self.inspect(xml) {
            Ok(parsed) => self.validate_parsed_message(parsed),
            Err(error) => ValidationReport::invalid(ValidationIssue::error(
                "ISO20022_BASIC_VALIDATION_ERROR",
                error.to_string(),
                Some("/Document".to_string()),
            )),
        }
    }

    pub fn validate_full(&self, xml: &str) -> ValidationReport {
        match self.inspect(xml) {
            Ok(parsed) => validate_message(&parsed),
            Err(error) => ValidationReport::invalid(ValidationIssue::error(
                "ISO20022_FULL_VALIDATION_ERROR",
                error.to_string(),
                Some("/Document".to_string()),
            )),
        }
    }

    fn validate_parsed_message(&self, parsed: ParsedMessage) -> ValidationReport {
        let mut report = ValidationReport::empty().with_metadata(
            parsed.common_fields.msg_id.clone(),
            Some(parsed.family.as_str().to_string()),
            Some(parsed.message_type.full_name.clone()),
        );

        validate_msg_id(&parsed, &mut report);
        validate_creation_datetime(&parsed, &mut report);
        validate_number_of_transactions(&parsed, &mut report);
        validate_control_sum(&parsed, &mut report);

        report
    }
}

fn validate_msg_id(parsed: &ParsedMessage, report: &mut ValidationReport) {
    if parsed.common_fields.msg_id.is_none() {
        report.add_error(
            "MISSING_MSG_ID",
            "GrpHdr/MsgId is required",
            Some("/Document/*/GrpHdr/MsgId".to_string()),
        );
    }
}

fn validate_creation_datetime(parsed: &ParsedMessage, report: &mut ValidationReport) {
    match parsed.common_fields.cre_dt_tm.as_deref() {
        Some(value) if DateTime::parse_from_rfc3339(value).is_err() => report.add_error(
            "INVALID_CRE_DT_TM",
            "GrpHdr/CreDtTm must be valid RFC3339 datetime",
            Some("/Document/*/GrpHdr/CreDtTm".to_string()),
        ),
        Some(_) => {}
        None => report.add_error(
            "MISSING_CRE_DT_TM",
            "GrpHdr/CreDtTm is required",
            Some("/Document/*/GrpHdr/CreDtTm".to_string()),
        ),
    }
}

fn validate_number_of_transactions(parsed: &ParsedMessage, report: &mut ValidationReport) {
    match parsed.common_fields.nb_of_txs.as_deref() {
        Some(value) => match value.parse::<u64>() {
            Ok(number) if number > 0 => {}
            Ok(_) => report.add_error(
                "INVALID_NB_OF_TXS",
                "GrpHdr/NbOfTxs must be greater than zero",
                Some("/Document/*/GrpHdr/NbOfTxs".to_string()),
            ),
            Err(_) => report.add_error(
                "INVALID_NB_OF_TXS",
                "GrpHdr/NbOfTxs must be numeric",
                Some("/Document/*/GrpHdr/NbOfTxs".to_string()),
            ),
        },
        None => report.add_warning(
            "MISSING_NB_OF_TXS",
            "GrpHdr/NbOfTxs was not found in the message",
            Some("/Document/*/GrpHdr/NbOfTxs".to_string()),
        ),
    }
}

fn validate_control_sum(parsed: &ParsedMessage, report: &mut ValidationReport) {
    match parsed.common_fields.ctrl_sum.as_deref() {
        Some(value) if value.parse::<Decimal>().is_err() => report.add_error(
            "INVALID_CTRL_SUM",
            "GrpHdr/CtrlSum must be a valid decimal amount",
            Some("/Document/*/GrpHdr/CtrlSum".to_string()),
        ),
        Some(_) => {}
        None => report.add_warning(
            "MISSING_CTRL_SUM",
            "GrpHdr/CtrlSum was not found in the message",
            Some("/Document/*/GrpHdr/CtrlSum".to_string()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::Validator;

    const VALID_XML: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-VALID-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>1</NbOfTxs>
            <CtrlSum>150.25</CtrlSum>
        </GrpHdr>
    </CstmrCdtTrfInitn>
</Document>
"#;

    #[test]
    fn validator_inspects_valid_message() {
        let parsed = Validator::new()
            .inspect(VALID_XML)
            .expect("valid XML should inspect");

        assert_eq!(parsed.message_id(), Some("MSG-VALID-001"));
        assert_eq!(parsed.message_type.full_name, "pain.001.001.03");
    }

    #[test]
    fn validator_returns_valid_report_for_valid_message() {
        let report = Validator::new().validate_basic(VALID_XML);

        assert!(report.valid);
        assert_eq!(report.message_id.as_deref(), Some("MSG-VALID-001"));
        assert_eq!(report.error_count(), 0);
    }

    #[test]
    fn validator_returns_report_for_malformed_xml() {
        let report = Validator::new().validate_basic("<Document>");

        assert!(!report.valid);
        assert_eq!(report.error_count(), 1);
        assert_eq!(report.issues[0].code, "ISO20022_BASIC_VALIDATION_ERROR");
    }

    #[test]
    fn validator_accumulates_missing_required_fields() {
        let xml = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr />
    </CstmrCdtTrfInitn>
</Document>
"#;

        let report = Validator::new().validate_basic(xml);

        assert!(!report.valid);
        assert_eq!(report.error_count(), 2);
        assert_eq!(report.warning_count(), 2);
    }

    #[test]
    fn validator_rejects_invalid_datetime() {
        let xml = VALID_XML.replace("2026-06-10T15:30:00Z", "10-06-2026");

        let report = Validator::new().validate_basic(&xml);

        assert!(!report.valid);
        assert!(
            report
                .issues
                .iter()
                .any(|issue| issue.code == "INVALID_CRE_DT_TM")
        );
    }

    #[test]
    fn validator_rejects_invalid_amount() {
        let xml = VALID_XML.replace("150.25", "15O.25");

        let report = Validator::new().validate_basic(&xml);

        assert!(!report.valid);
        assert!(
            report
                .issues
                .iter()
                .any(|issue| issue.code == "INVALID_CTRL_SUM")
        );
    }

    #[test]
    fn validator_rejects_zero_transactions() {
        let xml = VALID_XML.replace("<NbOfTxs>1</NbOfTxs>", "<NbOfTxs>0</NbOfTxs>");

        let report = Validator::new().validate_basic(&xml);

        assert!(!report.valid);
        assert!(
            report
                .issues
                .iter()
                .any(|issue| issue.code == "INVALID_NB_OF_TXS")
        );
    }
}
