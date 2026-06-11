use chrono::{DateTime, FixedOffset};
use rust_decimal::Decimal;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonValidationIssue {
    pub code: &'static str,
    pub field: String,
    pub message: String,
}

impl CommonValidationIssue {
    fn new(code: &'static str, field: &str, message: impl Into<String>) -> Self {
        Self {
            code,
            field: field.to_string(),
            message: message.into(),
        }
    }
}

pub fn required_text(field: &str, value: Option<&str>) -> Option<CommonValidationIssue> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(_) => None,
        None => Some(CommonValidationIssue::new(
            "missing_required_field",
            field,
            format!("Required field {field} is missing or empty"),
        )),
    }
}

pub fn required_attribute(
    element: &str,
    attribute: &str,
    value: Option<&str>,
) -> Option<CommonValidationIssue> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(_) => None,
        None => Some(CommonValidationIssue::new(
            "missing_required_attribute",
            &format!("{element}@{attribute}"),
            format!("Required attribute {attribute} is missing or empty in {element}"),
        )),
    }
}

pub fn validate_rfc3339_datetime(
    field: &str,
    value: &str,
) -> Result<DateTime<FixedOffset>, CommonValidationIssue> {
    DateTime::parse_from_rfc3339(value.trim()).map_err(|error| {
        CommonValidationIssue::new(
            "invalid_datetime",
            field,
            format!("Field {field} must be RFC3339 datetime: {error}"),
        )
    })
}

pub fn validate_decimal(field: &str, value: &str) -> Result<Decimal, CommonValidationIssue> {
    let decimal = Decimal::from_str(value.trim()).map_err(|error| {
        CommonValidationIssue::new(
            "invalid_decimal",
            field,
            format!("Field {field} must be a valid decimal amount: {error}"),
        )
    })?;

    if decimal.is_sign_negative() {
        return Err(CommonValidationIssue::new(
            "negative_decimal",
            field,
            format!("Field {field} must not be negative"),
        ));
    }

    Ok(decimal)
}

pub fn validate_nb_of_txs(field: &str, value: &str) -> Result<u32, CommonValidationIssue> {
    let count = value.trim().parse::<u32>().map_err(|error| {
        CommonValidationIssue::new(
            "invalid_transaction_count",
            field,
            format!("Field {field} must be a numeric transaction count: {error}"),
        )
    })?;

    if count == 0 {
        return Err(CommonValidationIssue::new(
            "invalid_transaction_count",
            field,
            format!("Field {field} must be greater than zero"),
        ));
    }

    Ok(count)
}

pub fn compare_nb_of_txs(
    field: &str,
    declared: u32,
    actual: usize,
) -> Option<CommonValidationIssue> {
    if declared as usize == actual {
        return None;
    }

    Some(CommonValidationIssue::new(
        "transaction_count_mismatch",
        field,
        format!("Declared transaction count {declared} does not match actual count {actual}"),
    ))
}

pub fn sum_decimals<'a, I>(field: &str, values: I) -> Result<Decimal, CommonValidationIssue>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut total = Decimal::ZERO;

    for value in values {
        total += validate_decimal(field, value)?;
    }

    Ok(total)
}

pub fn compare_ctrl_sum(
    field: &str,
    declared: Decimal,
    actual: Decimal,
) -> Option<CommonValidationIssue> {
    if declared == actual {
        return None;
    }

    Some(CommonValidationIssue::new(
        "control_sum_mismatch",
        field,
        format!("Declared control sum {declared} does not match actual sum {actual}"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_text_reports_missing_field() {
        let issue = required_text("GrpHdr/MsgId", Some(" "));

        assert!(issue.is_some());
        assert_eq!(
            issue.as_ref().map(|issue| issue.code),
            Some("missing_required_field")
        );
        assert_eq!(
            issue.as_ref().map(|issue| issue.field.as_str()),
            Some("GrpHdr/MsgId")
        );
    }

    #[test]
    fn validate_rfc3339_datetime_accepts_valid_value() {
        let parsed = validate_rfc3339_datetime("GrpHdr/CreDtTm", "2026-06-10T15:30:00Z");

        assert!(parsed.is_ok());
    }

    #[test]
    fn validate_rfc3339_datetime_rejects_invalid_value() {
        let parsed = validate_rfc3339_datetime("GrpHdr/CreDtTm", "2026-06-10 15:30:00");

        assert!(parsed.is_err());
        assert_eq!(
            parsed.err().as_ref().map(|issue| issue.code),
            Some("invalid_datetime")
        );
    }

    #[test]
    fn validate_decimal_accepts_money_value() {
        let parsed = validate_decimal("GrpHdr/CtrlSum", "1250.50");

        assert_eq!(parsed.ok(), Some(Decimal::new(125050, 2)));
    }

    #[test]
    fn required_attribute_reports_missing_ccy() {
        let issue = required_attribute("InstdAmt", "Ccy", None);

        assert!(issue.is_some());
        assert_eq!(
            issue.as_ref().map(|issue| issue.code),
            Some("missing_required_attribute")
        );
        assert_eq!(
            issue.as_ref().map(|issue| issue.field.as_str()),
            Some("InstdAmt@Ccy")
        );
    }

    #[test]
    fn validate_nb_of_txs_rejects_zero() {
        let parsed = validate_nb_of_txs("GrpHdr/NbOfTxs", "0");

        assert!(parsed.is_err());
        assert_eq!(
            parsed.err().as_ref().map(|issue| issue.code),
            Some("invalid_transaction_count")
        );
    }
}
