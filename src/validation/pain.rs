use roxmltree::{Document, Node};

use crate::validation::common::{
    CommonValidationIssue, compare_ctrl_sum, compare_nb_of_txs, required_attribute, required_text,
    validate_decimal, validate_nb_of_txs, validate_rfc3339_datetime,
};

pub fn validate_pain_001(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "CstmrCdtTrfInitn") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "CstmrCdtTrfInitn",
                "pain.001 requires CstmrCdtTrfInitn business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "CstmrCdtTrfInitn/GrpHdr", true);

    let payment_infos = direct_children(root, "PmtInf");
    if payment_infos.is_empty() {
        issues.push(issue(
            "missing_required_field",
            "CstmrCdtTrfInitn/PmtInf",
            "pain.001 requires at least one PmtInf block",
        ));
    }

    let transaction_count = count_descendants(root, "CdtTrfTxInf");
    let declared_count = direct_child(root, "GrpHdr")
        .and_then(|grp_hdr| direct_child_text(grp_hdr, "NbOfTxs"))
        .and_then(|value| validate_nb_of_txs("CstmrCdtTrfInitn/GrpHdr/NbOfTxs", value).ok());

    if let Some(declared_count) = declared_count
        && let Some(issue) = compare_nb_of_txs(
            "CstmrCdtTrfInitn/GrpHdr/NbOfTxs",
            declared_count,
            transaction_count,
        )
    {
        issues.push(issue);
    }

    let declared_sum = direct_child(root, "GrpHdr")
        .and_then(|grp_hdr| direct_child_text(grp_hdr, "CtrlSum"))
        .and_then(|value| validate_decimal("CstmrCdtTrfInitn/GrpHdr/CtrlSum", value).ok());

    let mut amount_values = Vec::new();

    for payment_info in payment_infos {
        if let Some(issue) = required_text(
            "CstmrCdtTrfInitn/PmtInf/Dbtr/Nm",
            descendant_text(payment_info, &["Dbtr", "Nm"]),
        ) {
            issues.push(issue);
        }

        let transactions = direct_children(payment_info, "CdtTrfTxInf");
        if transactions.is_empty() {
            issues.push(issue(
                "missing_required_field",
                "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf",
                "pain.001 requires at least one CdtTrfTxInf transaction",
            ));
        }

        for transaction in transactions {
            if let Some(issue) = required_text(
                "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/PmtId/EndToEndId",
                descendant_text(transaction, &["PmtId", "EndToEndId"]),
            ) {
                issues.push(issue);
            }

            match descendant(transaction, &["Amt", "InstdAmt"]) {
                Some(amount_node) => {
                    if let Some(amount_text) = text(amount_node) {
                        match validate_decimal(
                            "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/Amt/InstdAmt",
                            amount_text,
                        ) {
                            Ok(_) => amount_values.push(amount_text.to_string()),
                            Err(issue) => issues.push(issue),
                        }
                    } else {
                        issues.push(issue(
                            "missing_required_field",
                            "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/Amt/InstdAmt",
                            "pain.001 requires InstdAmt amount text",
                        ));
                    }

                    if let Some(issue) =
                        required_attribute("InstdAmt", "Ccy", amount_node.attribute("Ccy"))
                    {
                        issues.push(issue);
                    }
                }
                None => issues.push(issue(
                    "missing_required_field",
                    "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/Amt/InstdAmt",
                    "pain.001 requires InstdAmt",
                )),
            }

            if let Some(issue) = required_text(
                "CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/Cdtr/Nm",
                descendant_text(transaction, &["Cdtr", "Nm"]),
            ) {
                issues.push(issue);
            }
        }
    }

    if let Some(declared_sum) = declared_sum {
        let mut actual_sum = rust_decimal::Decimal::ZERO;
        let mut can_compare = true;

        for amount in amount_values {
            match validate_decimal("CstmrCdtTrfInitn/PmtInf/CdtTrfTxInf/Amt/InstdAmt", &amount) {
                Ok(value) => actual_sum += value,
                Err(issue) => {
                    can_compare = false;
                    issues.push(issue);
                }
            }
        }

        if can_compare
            && let Some(issue) =
                compare_ctrl_sum("CstmrCdtTrfInitn/GrpHdr/CtrlSum", declared_sum, actual_sum)
        {
            issues.push(issue);
        }
    }

    issues
}

pub fn validate_pain_002(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "CstmrPmtStsRpt") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "CstmrPmtStsRpt",
                "pain.002 requires CstmrPmtStsRpt business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "CstmrPmtStsRpt/GrpHdr", false);

    let original_group = direct_child(root, "OrgnlGrpInfAndSts");

    if let Some(original_group) = original_group {
        if let Some(issue) = required_text(
            "CstmrPmtStsRpt/OrgnlGrpInfAndSts/OrgnlMsgId",
            direct_child_text(original_group, "OrgnlMsgId"),
        ) {
            issues.push(issue);
        }

        if let Some(issue) = required_text(
            "CstmrPmtStsRpt/OrgnlGrpInfAndSts/OrgnlMsgNmId",
            direct_child_text(original_group, "OrgnlMsgNmId"),
        ) {
            issues.push(issue);
        }

        let group_status = direct_child_text(original_group, "GrpSts");

        if let Some(issue) = required_text("CstmrPmtStsRpt/OrgnlGrpInfAndSts/GrpSts", group_status)
        {
            issues.push(issue);
        }

        if group_status.map(str::trim) == Some("RJCT")
            && !has_rejection_reason(original_group)
            && !has_rejection_reason(root)
        {
            issues.push(issue(
                "missing_rejection_reason",
                "CstmrPmtStsRpt/OrgnlGrpInfAndSts/StsRsnInf",
                "pain.002 with RJCT status requires rejection reason",
            ));
        }
    } else {
        issues.push(issue(
            "missing_required_field",
            "CstmrPmtStsRpt/OrgnlGrpInfAndSts",
            "pain.002 requires OrgnlGrpInfAndSts",
        ));
    }

    issues
}

fn validate_group_header(
    issues: &mut Vec<CommonValidationIssue>,
    root: Node<'_, '_>,
    path: &str,
    requires_count_and_sum: bool,
) {
    let group_header = direct_child(root, "GrpHdr");

    let Some(group_header) = group_header else {
        issues.push(issue(
            "missing_required_field",
            path,
            "Message requires GrpHdr",
        ));
        return;
    };

    if let Some(issue) = required_text(
        &format!("{path}/MsgId"),
        direct_child_text(group_header, "MsgId"),
    ) {
        issues.push(issue);
    }

    match direct_child_text(group_header, "CreDtTm") {
        Some(value) => {
            if let Err(issue) = validate_rfc3339_datetime(&format!("{path}/CreDtTm"), value) {
                issues.push(issue);
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            &format!("{path}/CreDtTm"),
            "Message requires GrpHdr/CreDtTm",
        )),
    }

    if requires_count_and_sum {
        match direct_child_text(group_header, "NbOfTxs") {
            Some(value) => {
                if let Err(issue) = validate_nb_of_txs(&format!("{path}/NbOfTxs"), value) {
                    issues.push(issue);
                }
            }
            None => issues.push(issue(
                "missing_required_field",
                &format!("{path}/NbOfTxs"),
                "Message requires GrpHdr/NbOfTxs",
            )),
        }

        match direct_child_text(group_header, "CtrlSum") {
            Some(value) => {
                if let Err(issue) = validate_decimal(&format!("{path}/CtrlSum"), value) {
                    issues.push(issue);
                }
            }
            None => issues.push(issue(
                "missing_required_field",
                &format!("{path}/CtrlSum"),
                "Message requires GrpHdr/CtrlSum",
            )),
        }
    }
}

fn has_rejection_reason(node: Node<'_, '_>) -> bool {
    node.descendants().any(|candidate| {
        candidate.is_element()
            && matches!(candidate.tag_name().name(), "Cd" | "Prtry" | "AddtlInf")
            && text(candidate).is_some()
    })
}

fn first_element<'a>(document: &'a Document<'a>, name: &str) -> Option<Node<'a, 'a>> {
    document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == name)
}

fn direct_child<'a>(node: Node<'a, 'a>, name: &str) -> Option<Node<'a, 'a>> {
    node.children()
        .find(|child| child.is_element() && child.tag_name().name() == name)
}

fn direct_children<'a>(node: Node<'a, 'a>, name: &str) -> Vec<Node<'a, 'a>> {
    node.children()
        .filter(|child| child.is_element() && child.tag_name().name() == name)
        .collect()
}

fn count_descendants(node: Node<'_, '_>, name: &str) -> usize {
    node.descendants()
        .filter(|child| child.is_element() && child.tag_name().name() == name)
        .count()
}

fn descendant<'a>(node: Node<'a, 'a>, path: &[&str]) -> Option<Node<'a, 'a>> {
    let mut current = node;

    for segment in path {
        current = direct_child(current, segment)?;
    }

    Some(current)
}

fn descendant_text<'a>(node: Node<'a, 'a>, path: &[&str]) -> Option<&'a str> {
    descendant(node, path).and_then(text)
}

fn direct_child_text<'a>(node: Node<'a, 'a>, name: &str) -> Option<&'a str> {
    direct_child(node, name).and_then(text)
}

fn text<'a>(node: Node<'a, 'a>) -> Option<&'a str> {
    node.text().map(str::trim).filter(|value| !value.is_empty())
}

fn issue(code: &'static str, field: &str, message: impl Into<String>) -> CommonValidationIssue {
    CommonValidationIssue {
        code,
        field: field.to_string(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_PAIN_001: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-PAIN-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>2</NbOfTxs>
            <CtrlSum>300.50</CtrlSum>
        </GrpHdr>
        <PmtInf>
            <Dbtr>
                <Nm>ACME Corp</Nm>
            </Dbtr>
            <CdtTrfTxInf>
                <PmtId>
                    <EndToEndId>E2E-001</EndToEndId>
                </PmtId>
                <Amt>
                    <InstdAmt Ccy="USD">100.25</InstdAmt>
                </Amt>
                <Cdtr>
                    <Nm>Vendor One</Nm>
                </Cdtr>
            </CdtTrfTxInf>
            <CdtTrfTxInf>
                <PmtId>
                    <EndToEndId>E2E-002</EndToEndId>
                </PmtId>
                <Amt>
                    <InstdAmt Ccy="USD">200.25</InstdAmt>
                </Amt>
                <Cdtr>
                    <Nm>Vendor Two</Nm>
                </Cdtr>
            </CdtTrfTxInf>
        </PmtInf>
    </CstmrCdtTrfInitn>
</Document>
"#;

    const INVALID_PAIN_001: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId></MsgId>
            <CreDtTm>2026-06-10 15:30:00</CreDtTm>
            <NbOfTxs>3</NbOfTxs>
            <CtrlSum>999.00</CtrlSum>
        </GrpHdr>
        <PmtInf>
            <Dbtr>
                <Nm>ACME Corp</Nm>
            </Dbtr>
            <CdtTrfTxInf>
                <PmtId>
                    <EndToEndId>E2E-001</EndToEndId>
                </PmtId>
                <Amt>
                    <InstdAmt>100.25</InstdAmt>
                </Amt>
                <Cdtr>
                    <Nm>Vendor One</Nm>
                </Cdtr>
            </CdtTrfTxInf>
        </PmtInf>
    </CstmrCdtTrfInitn>
</Document>
"#;

    const VALID_PAIN_002: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.002.001.03">
    <CstmrPmtStsRpt>
        <GrpHdr>
            <MsgId>MSG-PAIN-002</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <OrgnlGrpInfAndSts>
            <OrgnlMsgId>MSG-PAIN-001</OrgnlMsgId>
            <OrgnlMsgNmId>pain.001.001.03</OrgnlMsgNmId>
            <GrpSts>ACCP</GrpSts>
        </OrgnlGrpInfAndSts>
    </CstmrPmtStsRpt>
</Document>
"#;

    const REJECTED_PAIN_002_WITHOUT_REASON: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.002.001.03">
    <CstmrPmtStsRpt>
        <GrpHdr>
            <MsgId>MSG-PAIN-002</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <OrgnlGrpInfAndSts>
            <OrgnlMsgId>MSG-PAIN-001</OrgnlMsgId>
            <OrgnlMsgNmId>pain.001.001.03</OrgnlMsgNmId>
            <GrpSts>RJCT</GrpSts>
        </OrgnlGrpInfAndSts>
    </CstmrPmtStsRpt>
</Document>
"#;

    #[test]
    fn pain_001_accepts_valid_message() {
        let issues = validate_pain_001(VALID_PAIN_001);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn pain_001_detects_invalid_common_count_sum_and_currency() {
        let issues = validate_pain_001(INVALID_PAIN_001);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_required_field"));
        assert!(codes.contains(&"invalid_datetime"));
        assert!(codes.contains(&"transaction_count_mismatch"));
        assert!(codes.contains(&"control_sum_mismatch"));
        assert!(codes.contains(&"missing_required_attribute"));
    }

    #[test]
    fn pain_002_accepts_valid_status_report() {
        let issues = validate_pain_002(VALID_PAIN_002);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn pain_002_rejected_status_requires_reason() {
        let issues = validate_pain_002(REJECTED_PAIN_002_WITHOUT_REASON);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_rejection_reason"));
    }
}
