use iso20022_payment_core::validate_basic;

#[cfg(feature = "security")]
fn valid_pain_xml() -> &'static str {
    r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-PAIN-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>1</NbOfTxs>
            <CtrlSum>100.00</CtrlSum>
        </GrpHdr>
        <PmtInf>
            <Dbtr>
                <Nm>ACME Payments</Nm>
            </Dbtr>
            <CdtTrfTxInf>
                <PmtId>
                    <EndToEndId>E2E-001</EndToEndId>
                </PmtId>
                <Amt>
                    <InstdAmt Ccy="USD">100.00</InstdAmt>
                </Amt>
                <Cdtr>
                    <Nm>Vendor One</Nm>
                </Cdtr>
            </CdtTrfTxInf>
        </PmtInf>
    </CstmrCdtTrfInitn>
</Document>
"#
}

#[cfg(feature = "security")]
use iso20022_payment_core::security::Digest;

#[cfg(feature = "security")]
#[test]
fn tampering_amount_changes_digest() {
    let original = valid_pain_xml();
    let tampered = original.replace(
        "<InstdAmt Ccy=\"USD\">100.00</InstdAmt>",
        "<InstdAmt Ccy=\"USD\">999.00</InstdAmt>",
    );

    let original_digest = Digest::xml_sha256(original);
    let tampered_digest = Digest::xml_sha256(&tampered);

    assert_ne!(original_digest, tampered_digest);
}

#[cfg(feature = "security")]
#[test]
fn tampering_currency_changes_digest() {
    let original = valid_pain_xml();
    let tampered = original.replace("Ccy=\"USD\"", "Ccy=\"EUR\"");

    let original_digest = Digest::xml_sha256(original);
    let tampered_digest = Digest::xml_sha256(&tampered);

    assert_ne!(original_digest, tampered_digest);
}

#[cfg(feature = "security")]
#[test]
fn tampering_msg_id_changes_digest() {
    let original = valid_pain_xml();
    let tampered = original.replace("MSG-PAIN-001", "MSG-PAIN-999");

    let original_digest = Digest::xml_sha256(original);
    let tampered_digest = Digest::xml_sha256(&tampered);

    assert_ne!(original_digest, tampered_digest);
}

#[test]
fn broken_xml_returns_controlled_error_report() {
    let report = validate_basic("<Document><Broken></Document>");

    assert!(!report.valid);
    assert!(!report.issues.is_empty());
}

#[cfg(not(feature = "security"))]
#[test]
fn tampering_digest_tests_require_security_feature() {
    let _ = "security feature disabled";
}
