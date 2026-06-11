use roxmltree::{Document, Node};

use crate::validation::common::{
    CommonValidationIssue, required_attribute, required_text, validate_decimal,
    validate_rfc3339_datetime,
};

pub fn validate_camt_053(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "BkToCstmrStmt") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "BkToCstmrStmt",
                "camt.053 requires BkToCstmrStmt business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "BkToCstmrStmt/GrpHdr");

    match direct_child(root, "Stmt") {
        Some(statement) => {
            if let Some(issue) =
                required_text("BkToCstmrStmt/Stmt/Id", direct_child_text(statement, "Id"))
            {
                issues.push(issue);
            }

            match descendant(statement, &["Acct"]) {
                Some(account) => {
                    if account_identifier(account).is_none() {
                        issues.push(issue(
                            "missing_required_field",
                            "BkToCstmrStmt/Stmt/Acct/Id",
                            "camt.053 requires statement account identifier",
                        ));
                    }
                }
                None => issues.push(issue(
                    "missing_required_field",
                    "BkToCstmrStmt/Stmt/Acct/Id",
                    "camt.053 requires statement account identifier",
                )),
            }

            let balances = direct_children(statement, "Bal");
            if balances.is_empty() {
                issues.push(issue(
                    "missing_required_field",
                    "BkToCstmrStmt/Stmt/Bal",
                    "camt.053 requires at least one balance",
                ));
            }

            for balance in balances {
                validate_optional_amount_with_currency(
                    &mut issues,
                    balance,
                    &["Amt"],
                    "BkToCstmrStmt/Stmt/Bal/Amt",
                    "Amt",
                );
            }

            for entry in direct_children(statement, "Ntry") {
                validate_optional_amount_with_currency(
                    &mut issues,
                    entry,
                    &["Amt"],
                    "BkToCstmrStmt/Stmt/Ntry/Amt",
                    "Amt",
                );
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            "BkToCstmrStmt/Stmt",
            "camt.053 requires Stmt",
        )),
    }

    issues
}

pub fn validate_camt_054(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "BkToCstmrDbtCdtNtfctn") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "BkToCstmrDbtCdtNtfctn",
                "camt.054 requires BkToCstmrDbtCdtNtfctn business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "BkToCstmrDbtCdtNtfctn/GrpHdr");

    match direct_child(root, "Ntfctn") {
        Some(notification) => {
            if let Some(issue) = required_text(
                "BkToCstmrDbtCdtNtfctn/Ntfctn/Id",
                direct_child_text(notification, "Id"),
            ) {
                issues.push(issue);
            }

            match descendant(notification, &["Acct"]) {
                Some(account) => {
                    if account_identifier(account).is_none() {
                        issues.push(issue(
                            "missing_required_field",
                            "BkToCstmrDbtCdtNtfctn/Ntfctn/Acct/Id",
                            "camt.054 requires notification account identifier",
                        ));
                    }
                }
                None => issues.push(issue(
                    "missing_required_field",
                    "BkToCstmrDbtCdtNtfctn/Ntfctn/Acct/Id",
                    "camt.054 requires notification account identifier",
                )),
            }

            let entries = direct_children(notification, "Ntry");
            if entries.is_empty() {
                issues.push(issue(
                    "missing_required_field",
                    "BkToCstmrDbtCdtNtfctn/Ntfctn/Ntry",
                    "camt.054 requires at least one notification entry",
                ));
            }

            for entry in entries {
                validate_required_amount_with_currency(
                    &mut issues,
                    entry,
                    &["Amt"],
                    "BkToCstmrDbtCdtNtfctn/Ntfctn/Ntry/Amt",
                    "Amt",
                );
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            "BkToCstmrDbtCdtNtfctn/Ntfctn",
            "camt.054 requires Ntfctn",
        )),
    }

    issues
}

pub fn validate_camt_056(xml: &str) -> Vec<CommonValidationIssue> {
    let document = match Document::parse(xml) {
        Ok(document) => document,
        Err(error) => return vec![issue("xml_parsing_error", "Document", error.to_string())],
    };

    let root = match first_element(&document, "FIToFIPmtCxlReq") {
        Some(root) => root,
        None => {
            return vec![issue(
                "missing_business_root",
                "FIToFIPmtCxlReq",
                "camt.056 requires FIToFIPmtCxlReq business root",
            )];
        }
    };

    let mut issues = Vec::new();

    validate_group_header(&mut issues, root, "FIToFIPmtCxlReq/GrpHdr");

    match direct_child(root, "Undrlyg") {
        Some(underlying) => {
            let transactions = direct_children(underlying, "TxInf");

            if transactions.is_empty() {
                issues.push(issue(
                    "missing_required_field",
                    "FIToFIPmtCxlReq/Undrlyg/TxInf",
                    "camt.056 requires underlying transaction information",
                ));
            }

            for transaction in transactions {
                if let Some(issue) = required_text(
                    "FIToFIPmtCxlReq/Undrlyg/TxInf/OrgnlEndToEndId",
                    direct_child_text(transaction, "OrgnlEndToEndId"),
                ) {
                    issues.push(issue);
                }

                if !has_cancellation_reason_or_identifier(transaction) {
                    issues.push(issue(
                        "missing_cancellation_reason",
                        "FIToFIPmtCxlReq/Undrlyg/TxInf/CxlRsnInf",
                        "camt.056 requires cancellation reason or cancellation case identifier",
                    ));
                }
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            "FIToFIPmtCxlReq/Undrlyg",
            "camt.056 requires Undrlyg",
        )),
    }

    issues
}

fn validate_group_header(issues: &mut Vec<CommonValidationIssue>, root: Node<'_, '_>, path: &str) {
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
}

fn validate_required_amount_with_currency(
    issues: &mut Vec<CommonValidationIssue>,
    node: Node<'_, '_>,
    path: &[&str],
    field: &str,
    amount_element: &str,
) {
    match descendant(node, path) {
        Some(amount_node) => validate_amount_node(issues, amount_node, field, amount_element),
        None => issues.push(issue(
            "missing_required_field",
            field,
            format!("Message requires {field}"),
        )),
    }
}

fn validate_optional_amount_with_currency(
    issues: &mut Vec<CommonValidationIssue>,
    node: Node<'_, '_>,
    path: &[&str],
    field: &str,
    amount_element: &str,
) {
    if let Some(amount_node) = descendant(node, path) {
        validate_amount_node(issues, amount_node, field, amount_element);
    }
}

fn validate_amount_node(
    issues: &mut Vec<CommonValidationIssue>,
    amount_node: Node<'_, '_>,
    field: &str,
    amount_element: &str,
) {
    match text(amount_node) {
        Some(value) => {
            if let Err(issue) = validate_decimal(field, value) {
                issues.push(issue);
            }
        }
        None => issues.push(issue(
            "missing_required_field",
            field,
            format!("Message requires amount text in {field}"),
        )),
    }

    if let Some(issue) = required_attribute(amount_element, "Ccy", amount_node.attribute("Ccy")) {
        issues.push(issue);
    }
}

fn has_cancellation_reason_or_identifier(node: Node<'_, '_>) -> bool {
    node.descendants().any(|candidate| {
        candidate.is_element()
            && matches!(
                candidate.tag_name().name(),
                "Cd" | "Prtry" | "AddtlInf" | "Id"
            )
            && text(candidate).is_some()
    })
}

fn account_identifier<'a>(node: Node<'a, 'a>) -> Option<&'a str> {
    node.descendants()
        .filter(|candidate| candidate.is_element() && candidate.tag_name().name() == "Id")
        .find_map(text)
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

    const VALID_CAMT_053: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
    <BkToCstmrStmt>
        <GrpHdr>
            <MsgId>MSG-CAMT-053</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <Stmt>
            <Id>STMT-001</Id>
            <Acct>
                <Id>
                    <Othr>
                        <Id>ACC-001</Id>
                    </Othr>
                </Id>
            </Acct>
            <Bal>
                <Amt Ccy="USD">1000.00</Amt>
            </Bal>
            <Ntry>
                <Amt Ccy="USD">100.00</Amt>
            </Ntry>
        </Stmt>
    </BkToCstmrStmt>
</Document>
"#;

    const INVALID_CAMT_053: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
    <BkToCstmrStmt>
        <GrpHdr>
            <MsgId>MSG-CAMT-053</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
    </BkToCstmrStmt>
</Document>
"#;

    const VALID_CAMT_054: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.054.001.02">
    <BkToCstmrDbtCdtNtfctn>
        <GrpHdr>
            <MsgId>MSG-CAMT-054</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <Ntfctn>
            <Id>NTF-001</Id>
            <Acct>
                <Id>
                    <Othr>
                        <Id>ACC-001</Id>
                    </Othr>
                </Id>
            </Acct>
            <Ntry>
                <Amt Ccy="USD">100.00</Amt>
            </Ntry>
        </Ntfctn>
    </BkToCstmrDbtCdtNtfctn>
</Document>
"#;

    const INVALID_CAMT_054: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.054.001.02">
    <BkToCstmrDbtCdtNtfctn>
        <GrpHdr>
            <MsgId>MSG-CAMT-054</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <Ntfctn>
            <Id>NTF-001</Id>
            <Acct>
                <Id>
                    <Othr>
                        <Id>ACC-001</Id>
                    </Othr>
                </Id>
            </Acct>
            <Ntry>
                <Amt>100.00</Amt>
            </Ntry>
        </Ntfctn>
    </BkToCstmrDbtCdtNtfctn>
</Document>
"#;

    const VALID_CAMT_056: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.056.001.08">
    <FIToFIPmtCxlReq>
        <GrpHdr>
            <MsgId>MSG-CAMT-056</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <Undrlyg>
            <TxInf>
                <OrgnlEndToEndId>E2E-001</OrgnlEndToEndId>
                <CxlRsnInf>
                    <Rsn>
                        <Cd>CUST</Cd>
                    </Rsn>
                </CxlRsnInf>
            </TxInf>
        </Undrlyg>
    </FIToFIPmtCxlReq>
</Document>
"#;

    const INVALID_CAMT_056: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.056.001.08">
    <FIToFIPmtCxlReq>
        <GrpHdr>
            <MsgId>MSG-CAMT-056</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
        </GrpHdr>
        <Undrlyg>
            <TxInf />
        </Undrlyg>
    </FIToFIPmtCxlReq>
</Document>
"#;

    #[test]
    fn camt_053_accepts_valid_statement() {
        let issues = validate_camt_053(VALID_CAMT_053);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn camt_053_detects_missing_statement() {
        let issues = validate_camt_053(INVALID_CAMT_053);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_required_field"));
    }

    #[test]
    fn camt_054_accepts_valid_notification() {
        let issues = validate_camt_054(VALID_CAMT_054);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn camt_054_detects_missing_currency() {
        let issues = validate_camt_054(INVALID_CAMT_054);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_required_attribute"));
    }

    #[test]
    fn camt_056_accepts_valid_cancellation_request() {
        let issues = validate_camt_056(VALID_CAMT_056);

        assert!(issues.is_empty(), "Unexpected issues: {issues:?}");
    }

    #[test]
    fn camt_056_requires_underlying_transaction_details() {
        let issues = validate_camt_056(INVALID_CAMT_056);
        let codes: Vec<&str> = issues.iter().map(|issue| issue.code).collect();

        assert!(codes.contains(&"missing_required_field"));
        assert!(codes.contains(&"missing_cancellation_reason"));
    }
}
