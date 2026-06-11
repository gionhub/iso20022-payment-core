use criterion::{Criterion, criterion_group, criterion_main};
use iso20022_payment_core::{parse_document, validate_basic, validate_full};

fn valid_pain_xml() -> &'static str {
    r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-BENCH-001</MsgId>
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
                    <EndToEndId>E2E-BENCH-001</EndToEndId>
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

fn parser_benchmarks(c: &mut Criterion) {
    let xml = valid_pain_xml();

    c.bench_function("parse_document_valid_pain", |b| {
        b.iter(|| parse_document(xml))
    });

    c.bench_function("validate_basic_valid_pain", |b| {
        b.iter(|| validate_basic(xml))
    });

    c.bench_function("validate_full_valid_pain", |b| {
        b.iter(|| validate_full(xml))
    });
}

#[cfg(feature = "security")]
fn security_benchmarks(c: &mut Criterion) {
    use iso20022_payment_core::security::Digest;

    let xml = valid_pain_xml();

    c.bench_function("security_xml_sha256_valid_pain", |b| {
        b.iter(|| Digest::xml_sha256(xml))
    });
}

#[cfg(not(feature = "security"))]
fn security_benchmarks(_c: &mut Criterion) {}

criterion_group!(benches, parser_benchmarks, security_benchmarks);
criterion_main!(benches);
