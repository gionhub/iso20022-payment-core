pub mod camt;
pub mod common;
pub mod pacs;
pub mod pain;

use crate::model::{MessageFamily, ParsedMessage};
use crate::report::{ValidationIssue, ValidationReport};
use crate::validation::common::CommonValidationIssue;

pub trait MessageValidator {
    fn validate(&self, parsed: &ParsedMessage) -> ValidationReport;
}

pub fn validate_message(parsed: &ParsedMessage) -> ValidationReport {
    let mut report = ValidationReport::empty().with_metadata(
        parsed.common_fields.msg_id.clone(),
        Some(parsed.family.as_str().to_string()),
        Some(parsed.message_type.full_name.clone()),
    );

    let kind = parsed.message_type.kind();
    let issues = match parsed.message_type.family {
        MessageFamily::Pain => match kind.as_str() {
            "pain.001" => pain::validate_pain_001(&parsed.raw_xml),
            "pain.002" => pain::validate_pain_002(&parsed.raw_xml),
            _ => vec![unsupported_message(&parsed.message_type.full_name)],
        },
        MessageFamily::Pacs => match kind.as_str() {
            "pacs.008" => pacs::validate_pacs_008(&parsed.raw_xml),
            "pacs.002" => pacs::validate_pacs_002(&parsed.raw_xml),
            "pacs.004" => pacs::validate_pacs_004(&parsed.raw_xml),
            _ => vec![unsupported_message(&parsed.message_type.full_name)],
        },
        MessageFamily::Camt => match kind.as_str() {
            "camt.053" => camt::validate_camt_053(&parsed.raw_xml),
            "camt.054" => camt::validate_camt_054(&parsed.raw_xml),
            "camt.056" => camt::validate_camt_056(&parsed.raw_xml),
            _ => vec![unsupported_message(&parsed.message_type.full_name)],
        },
    };

    for issue in issues {
        report.add_issue(to_report_issue(issue));
    }

    report
}

fn unsupported_message(message_type: &str) -> CommonValidationIssue {
    CommonValidationIssue {
        code: "unsupported_message_type",
        field: "Document".to_string(),
        message: format!("Message type {message_type} is not supported by validate_full"),
    }
}

fn to_report_issue(issue: CommonValidationIssue) -> ValidationIssue {
    ValidationIssue::error(issue.code, issue.message, Some(issue.field))
}
