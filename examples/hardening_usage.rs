#[cfg(all(feature = "security", feature = "xml_normalization"))]
use iso20022_payment_core::{security::Digest, xml_normalization::XmlNormalizer};

#[cfg(all(feature = "security", feature = "xml_normalization"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn><GrpHdr><MsgId>MSG-HARDENING-001</MsgId><CreDtTm>2026-06-10T15:30:00Z</CreDtTm><NbOfTxs>1</NbOfTxs><CtrlSum>100.00</CtrlSum></GrpHdr></CstmrCdtTrfInitn></Document>"#;

    let digest = Digest::xml_sha256(xml);
    let normalized = XmlNormalizer::normalize(xml)?;
    let normalized_digest = XmlNormalizer::normalized_sha256(xml)?;

    println!("XML SHA-256: {}", digest.0);
    println!("Normalized XML length: {}", normalized.value.len());
    println!("Normalized XML SHA-256: {}", normalized_digest);

    Ok(())
}

#[cfg(not(all(feature = "security", feature = "xml_normalization")))]
fn main() {
    println!("Enable features: security xml_normalization");
}
