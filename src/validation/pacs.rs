use roxmltree::{Document, Node};
use rust_decimal::Decimal;

use crate::validation::common::{
    CommonValidationIssue, compare_ctrl_sum, compare_nb_of_txs, required_attribute, required_text,
    validate_decimal, validate_nb_of_txs, validate_rfc3339_datetime,
};

pub fn validate_pacs_008(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "FIToFICstmrCdtTrf") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "FIToFICstmrCdtTrf",
                "pacs.008 requires FIToFICstmrCdtTrf business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "FIToFICstmrCdtTrf/GrpHdr", true);

    let transactions = direct_children(root, "CdtTrfTxInf");
    if transactions.is_empty() {
        issues.push(issue(
            "missing_required_field",
            "FIToFICstmrCdtTrf/CdtTrfTxInf",
            "pacs.008 requires at least one CdtTrfTxInf transaction",
        ));
    }

    let declared_count = direct_child(root, "GrpHdr")
        .and_then(|grp_hdr| direct_child_text(grp_hdr, "NbOfTxs"))
        .and_then(|value| validate_nb_of_txs("FIToFICstmrCdtTrf/GrpHdr/NbOfTxs", value).ok());

    if let Some(declared_count) = declared_count
        && let Some(issue) = compare_nb_of_txs(
            "FIToFICstmrCdtTrf/GrpHdr/NbOfTxs",
            declared_count,
            transactions.len(),
        )
    {
        issues.push(issue);
    }

    let declared_sum = direct_child(root, "GrpHdr")
        .and_then(|grp_hdr| direct_child_text(grp_hdr, "CtrlSum"))
        .and_then(|value| validate_decimal("FIToFICstmrCdtTrf/GrpHdr/CtrlSum", value).ok());

    let mut actual_sum = Decimal::ZERO;
    let mut can_compare_sum = true;

    for transaction in transactions {
        if let Some(issue) = required_text(
            "FIToFICstmrCdtTrf/CdtTrfTxInf/PmtId/InstrId",
            descendant_text(transaction, &["PmtId", "InstrId"]),
        ) {
            issues.push(issue);
        }

        if let Some(issue) = required_text(
            "FIToFICstmrCdtTrf/CdtTrfTxInf/PmtId/EndToEndId",
            descendant_text(transaction, &["PmtId", "EndToEndId"]),
        ) {
            issues.push(issue);
        }

        match direct_child(transaction, "IntrBkSttlmAmt") {
            Some(amount_node) => {
                if let Some(amount_text) = text(amount_node) {
                    match validate_decimal(
                        "FIToFICstmrCdtTrf/CdtTrfTxInf/IntrBkSttlmAmt",
                        amount_text,
                    ) {
                        Ok(value) => actual_sum += value,
                        Err(issue) => {
                            can_compare_sum = false;
                            issues.push(issue);
                        }
                    }
                } else {
                    issues.push(issue(
                        "missing_required_field",
                        "FIToFICstmrCdtTrf/CdtTrfTxInf/IntrBkSttlmAmt",
                        "pacs.008 requires IntrBkSttlmAmt amount text",
                    ));
                }

                if let Some(issue) =
                    required_attribute("IntrBkSttlmAmt", "Ccy", amount_node.attribute("Ccy"))
                {
                    issues.push(issue);
                }
            }
            None => issues.push(issue(
                "missing_required_field",
                "FIToFICstmrCdtTrf/CdtTrfTxInf/IntrBkSttlmAmt",
                "pacs.008 requires IntrBkSttlmAmt",
            )),
        }

        if !has_child(transaction, "InstgAgt") {
            issues.push(issue(
                "missing_required_field",
                "FIToFICstmrCdtTrf/CdtTrfTxInf/InstgAgt",
                "pacs.008 requires InstgAgt",
            ));
        }

        if !has_child(transaction, "InstdAgt") {
            issues.push(issue(
                "missing_required_field",
                "FIToFICstmrCdtTrf/CdtTrfTxInf/InstdAgt",
                "pacs.008 requires InstdAgt",
            ));
        }
    }

    if let Some(declared_sum) = declared_sum
        && can_compare_sum
        && let Some(issue) =
            compare_ctrl_sum("FIToFICstmrCdtTrf/GrpHdr/CtrlSum", declared_sum, actual_sum)
    {
        issues.push(issue);
    }

    issues
}

pub fn validate_pacs_002(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "FIToFIPmtStsRpt") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "FIToFIPmtStsRpt",
                "pacs.002 requires FIToFIPmtStsRpt business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "FIToFIPmtStsRpt/GrpHdr", false);

    let transactions = direct_children(root, "TxInfAndSts");
    if transactions.is_empty() {
        issues.push(issue(
            "missing_required_field",
            "FIToFIPmtStsRpt/TxInfAndSts",
            "pacs.002 requires at least one TxInfAndSts block",
        ));
    }

    for transaction in transactions {
        if let Some(issue) = required_text(
            "FIToFIPmtStsRpt/TxInfAndSts/OrgnlEndToEndId",
            direct_child_text(transaction, "OrgnlEndToEndId"),
        ) {
            issues.push(issue);
        }

        let tx_status = direct_child_text(transaction, "TxSts");

        if let Some(issue) = required_text("FIToFIPmtStsRpt/TxInfAndSts/TxSts", tx_status) {
            issues.push(issue);
        }

        if tx_status.map(str::trim) == Some("RJCT") && !has_rejection_reason(transaction) {
            issues.push(issue(
                "missing_rejection_reason",
                "FIToFIPmtStsRpt/TxInfAndSts/StsRsnInf",
                "pacs.002 with RJCT status requires rejection reason",
            ));
        }
    }

    issues
}

pub fn validate_pacs_004(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "PmtRtr") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "PmtRtr",
                "pacs.004 requires PmtRtr business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "PmtRtr/GrpHdr", false);

    match direct_child(root, "OrgnlGrpInf") {
        Some(original_group) => {
            if let Some(issue) = required_text(
                "PmtRtr/OrgnlGrpInf/OrgnlMsgId",
                direct_child_text(original_group, "OrgnlMsgId"),
            ) {
                issues.push(issue);
            }

            if let Some(issue) = required_text(
                "PmtRtr/OrgnlGrpInf/OrgnlMsgNmId",
                direct_child_text(original_group, "OrgnlMsgNmId"),
            ) {
                issues.push(issue);
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            "PmtRtr/OrgnlGrpInf",
            "pacs.004 requires OrgnlGrpInf",
        )),
    }

    let transactions = direct_children(root, "TxInf");
    if transactions.is_empty() {
        issues.push(issue(
            "missing_required_field",
            "PmtRtr/TxInf",
            "pacs.004 requires at least one TxInf block",
        ));
    }

    for transaction in transactions {
        if let Some(issue) = required_text(
            "PmtRtr/TxInf/OrgnlEndToEndId",
            direct_child_text(transaction, "OrgnlEndToEndId"),
        ) {
            issues.push(issue);
        }

        if !has_original_transaction_reference(transaction) {
            issues.push(issue(
                "missing_original_transaction_reference",
                "PmtRtr/TxInf",
                "pacs.004 requires original transaction reference",
            ));
        }

        match direct_child(transaction, "RtrdIntrBkSttlmAmt") {
            Some(amount_node) => {
                if let Some(amount_text) = text(amount_node) {
                    if let Err(issue) =
                        validate_decimal("PmtRtr/TxInf/RtrdIntrBkSttlmAmt", amount_text)
                    {
                        issues.push(issue);
                    }
                } else {
                    issues.push(issue(
                        "missing_required_field",
                        "PmtRtr/TxInf/RtrdIntrBkSttlmAmt",
                        "pacs.004 requires RtrdIntrBkSttlmAmt amount text",
                    ));
                }

                if let Some(issue) =
                    required_attribute("RtrdIntrBkSttlmAmt", "Ccy", amount_node.attribute("Ccy"))
                {
                    issues.push(issue);
                }
            }
            None => issues.push(issue(
                "missing_required_field",
                "PmtRtr/TxInf/RtrdIntrBkSttlmAmt",
                "pacs.004 requires RtrdIntrBkSttlmAmt",
            )),
        }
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

fn has_original_transaction_reference(node: Node<'_, '_>) -> bool {
    ["OrgnlEndToEndId", "OrgnlInstrId", "OrgnlTxId"]
        .iter()
        .any(|name| direct_child_text(node, name).is_some())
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

fn has_child(node: Node<'_, '_>, name: &str) -> bool {
    node.children()
        .any(|child| child.is_element() && child.tag_name().name() == name)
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

    const VALID_PACS_008: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
    <FIToFICstmrCdtTrf>
        <GrpHdr>
            <MsgId>MSG-PACS-008</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>2</NbOfTxs>
            <CtrlSum>300.50</CtrlSum>
        </GrpHdr>
        <CdtTrfTxInf>
            <PmtId>
                <InstrId>INSTR-001</InstrId>
                <EndToEndId>E2E-001</EndToEndId>
            </PmtId>
            <IntrBkSttlmAmt Ccy="USD">100.25</IntrBkSttlmAmt>
            <InstgAgt>
                <FinInstnId>
                    <BICFI>AAAAUS33</BICFI>
                </FinInstnId>
            </InstgAgt>
            <InstdAgt>
                <FinInstnId>
                    <BICFI>BBBBUS33</BICFI>
                </FinInstnId>
            </InstdAgt>
        </CdtTrfTxInf>
        <CdtTrfTxInf>
            <PmtId>
                <InstrId>INSTR-002</InstrId>
                <EndToEndId>E2E-002</EndToEndId>
            </PmtId>
            <IntrBkSttlmAmt Ccy="USD">200.25</IntrBkSttlmAmt>
            <InstgAgt>
                <FinInstnId>
                    <BICFI>AAAAUS33</BICFI>
                </FinInstnId>
            </InstgAgt>
            <InstdAgt>
                <FinInstnId>
                    <BICFI>BBBBUS33</BICFI>
                </FinInstnId>
            </InstdAgt>
        </CdtTrfTxInf>
    </FIToFICstmrCdtTrf>
</Document>
"#;

    const INVALID_PACS_008: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
    <FIToFICstmrCdtTrf>
        <GrpHdr>
            <MsgId>MSG-PACS-008</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>3</NbOfTxs>
            <CtrlSum>999.00</CtrlSum>
        </GrpHdr>
        <CdtTrfTxInf>
            <PmtId>
                <InstrId>INSTR-001</InstrId>
                <EndToEndId>E2E-001</EndToEndId>
            </PmtId>
            <IntrBkSttlmAmt>100.25</IntrBkSttlmAmt>
        </CdtTrfTxInf>
    </FIToFICstmrCdtTrf>
</Document>
"#;

    const VALID_PACS_002: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.002.001.10">
    <FIToFIPmtStsRpt>
        <GrpHdr>
            <MsgId>MSG-PACS-002</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <TxInfAndSts>
            <OrgnlEndToEndId>E2E-001</OrgnlEndToEndId>
            <TxSts>ACSP</TxSts>
        </TxInfAndSts>
    </FIToFIPmtStsRpt>
</Document>
"#;

    const REJECTED_PACS_002_WITHOUT_REASON: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.002.001.10">
    <FIToFIPmtStsRpt>
        <GrpHdr>
            <MsgId>MSG-PACS-002</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <TxInfAndSts>
            <OrgnlEndToEndId>E2E-001</OrgnlEndToEndId>
            <TxSts>RJCT</TxSts>
        </TxInfAndSts>
    </FIToFIPmtStsRpt>
</Document>
"#;

    const VALID_PACS_004: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.004.001.09">
    <PmtRtr>
        <GrpHdr>
            <MsgId>MSG-PACS-004</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <OrgnlGrpInf>
            <OrgnlMsgId>MSG-PACS-008</OrgnlMsgId>
            <OrgnlMsgNmId>pacs.008.001.08</OrgnlMsgNmId>
        </OrgnlGrpInf>
        <TxInf>
            <OrgnlEndToEndId>E2E-001</OrgnlEndToEndId>
            <RtrdIntrBkSttlmAmt Ccy="USD">100.25</RtrdIntrBkSttlmAmt>
        </TxInf>
    </PmtRtr>
</Document>
"#;

    #[test]
    fn pacs_008_accepts_valid_credit_transfer() {
        let issues = validate_pacs_008(VALID_PACS_008);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn pacs_008_detects_count_sum_currency_and_agents() {
        let issues = validate_pacs_008(INVALID_PACS_008);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"transaction_count_mismatch"));
        assert!(codes.contains(&"control_sum_mismatch"));
        assert!(codes.contains(&"missing_required_attribute"));
        assert!(codes.contains(&"missing_required_field"));
    }

    #[test]
    fn pacs_002_accepts_valid_status_report() {
        let issues = validate_pacs_002(VALID_PACS_002);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn pacs_002_rejected_status_requires_reason() {
        let issues = validate_pacs_002(REJECTED_PACS_002_WITHOUT_REASON);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_rejection_reason"));
    }

    #[test]
    fn pacs_004_accepts_valid_payment_return() {
        let issues = validate_pacs_004(VALID_PACS_004);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }
}
