use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub xpath: Option<String>,
}

impl ValidationIssue {
    pub fn new(
        severity: Severity,
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            message: message.into(),
            xpath,
        }
    }

    pub fn error(
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) -> Self {
        Self::new(Severity::Error, code, message, xpath)
    }

    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) -> Self {
        Self::new(Severity::Warning, code, message, xpath)
    }

    pub fn info(
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) -> Self {
        Self::new(Severity::Info, code, message, xpath)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub message_id: Option<String>,
    pub family: Option<String>,
    pub message_type: Option<String>,
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn valid(
        message_id: Option<String>,
        family: Option<String>,
        message_type: Option<String>,
    ) -> Self {
        Self {
            valid: true,
            message_id,
            family,
            message_type,
            issues: Vec::new(),
        }
    }

    pub fn invalid(issue: ValidationIssue) -> Self {
        Self {
            valid: false,
            message_id: None,
            family: None,
            message_type: None,
            issues: vec![issue],
        }
    }

    pub fn empty() -> Self {
        Self {
            valid: true,
            message_id: None,
            family: None,
            message_type: None,
            issues: Vec::new(),
        }
    }

    pub fn with_metadata(
        mut self,
        message_id: Option<String>,
        family: Option<String>,
        message_type: Option<String>,
    ) -> Self {
        self.message_id = message_id;
        self.family = family;
        self.message_type = message_type;
        self
    }

    pub fn add_issue(&mut self, issue: ValidationIssue) {
        if issue.severity == Severity::Error {
            self.valid = false;
        }

        self.issues.push(issue);
    }

    pub fn add_error(
        &mut self,
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) {
        self.add_issue(ValidationIssue::error(code, message, xpath));
    }

    pub fn add_warning(
        &mut self,
        code: impl Into<String>,
        message: impl Into<String>,
        xpath: Option<String>,
    ) {
        self.add_issue(ValidationIssue::warning(code, message, xpath));
    }

    pub fn error_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.severity == Severity::Warning)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::{Severity, ValidationIssue, ValidationReport};

    #[test]
    fn valid_report_has_no_issues() {
        let report = ValidationReport::valid(
            Some("MSG-001".to_string()),
            Some("pain".to_string()),
            Some("pain.001.001.03".to_string()),
        );

        assert!(report.valid);
        assert_eq!(report.message_id.as_deref(), Some("MSG-001"));
        assert_eq!(report.family.as_deref(), Some("pain"));
        assert_eq!(report.message_type.as_deref(), Some("pain.001.001.03"));
        assert!(report.issues.is_empty());
    }

    #[test]
    fn invalid_report_contains_issue() {
        let report = ValidationReport::invalid(ValidationIssue::error(
            "XML_PARSE_ERROR",
            "XML could not be parsed",
            Some("/Document".to_string()),
        ));

        assert!(!report.valid);
        assert_eq!(report.issues.len(), 1);
        assert_eq!(report.issues[0].severity, Severity::Error);
        assert_eq!(report.issues[0].code, "XML_PARSE_ERROR");
    }

    #[test]
    fn warning_issue_does_not_make_report_invalid() {
        let mut report = ValidationReport::valid(None, None, None);

        report.add_issue(ValidationIssue::warning(
            "BASIC_WARNING",
            "Only basic validation was executed",
            None,
        ));

        assert!(report.valid);
        assert_eq!(report.issues.len(), 1);
    }

    #[test]
    fn report_adds_error_and_marks_invalid() {
        let mut report = ValidationReport::empty();

        report.add_error(
            "MISSING_MSG_ID",
            "GrpHdr/MsgId is required",
            Some("/Document/*/GrpHdr/MsgId".to_string()),
        );

        assert!(!report.valid);
        assert_eq!(report.error_count(), 1);
        assert_eq!(report.warning_count(), 0);
    }

    #[test]
    fn report_keeps_metadata_when_added() {
        let report = ValidationReport::empty().with_metadata(
            Some("MSG-001".to_string()),
            Some("pain".to_string()),
            Some("pain.001.001.03".to_string()),
        );

        assert!(report.valid);
        assert_eq!(report.message_id.as_deref(), Some("MSG-001"));
        assert_eq!(report.family.as_deref(), Some("pain"));
        assert_eq!(report.message_type.as_deref(), Some("pain.001.001.03"));
    }
}
