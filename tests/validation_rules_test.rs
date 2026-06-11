use iso20022_payment_core::validate_full;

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

#[test]
fn validation_rules_validate_full_accepts_valid_camt_053() {
    let report = validate_full(VALID_CAMT_053);

    assert!(report.valid, "Unexpected report: {report:?}");
    assert_eq!(report.family.as_deref(), Some("camt"));
    assert_eq!(report.message_type.as_deref(), Some("camt.053.001.02"));
    assert_eq!(report.error_count(), 0);
}

#[test]
fn validation_rules_validate_full_rejects_invalid_camt_053() {
    let report = validate_full(INVALID_CAMT_053);

    assert!(!report.valid);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.code == "missing_required_field")
    );
}
