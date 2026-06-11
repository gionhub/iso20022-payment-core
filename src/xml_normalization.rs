//! Deterministic XML normalization helpers.
//!
//! This module does not implement official XML C14N.
//! It must not be used as a productive XMLDSig canonicalization layer.
//!
//! The normalization implemented here is intended for local hashing,
//! reproducible tests and tampering detection inside this MVP.

use sha2::{Digest as ShaDigest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedXml {
    pub value: String,
}

pub struct XmlNormalizer;

impl XmlNormalizer {
    pub fn normalize(xml: &str) -> crate::Result<NormalizedXml> {
        crate::parse_document(xml)?;

        let document = roxmltree::Document::parse(xml)
            .map_err(|err| crate::Iso20022Error::XmlNormalization(err.to_string()))?;

        let root = document.root_element();
        let mut value = String::new();

        render_element(root, &mut value, true);

        Ok(NormalizedXml { value })
    }

    pub fn normalized_sha256(xml: &str) -> crate::Result<String> {
        let normalized = Self::normalize(xml)?;
        let mut hasher = Sha256::new();

        hasher.update(normalized.value.as_bytes());

        Ok(hex::encode(hasher.finalize()))
    }
}

fn render_element(node: roxmltree::Node<'_, '_>, output: &mut String, is_root: bool) {
    output.push('<');
    output.push_str(node.tag_name().name());

    let mut attributes: Vec<(String, String)> = Vec::new();

    if is_root {
        if let Some(namespace) = node.tag_name().namespace() {
            attributes.push(("xmlns".to_string(), namespace.to_string()));
        }
    }

    for attribute in node.attributes() {
        attributes.push((attribute.name().to_string(), attribute.value().to_string()));
    }

    attributes.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));

    for (name, value) in attributes {
        output.push(' ');
        output.push_str(&name);
        output.push_str("=\"");
        output.push_str(&escape_attribute(&value));
        output.push('"');
    }

    output.push('>');

    for child in node.children() {
        if child.is_element() {
            render_element(child, output, false);
        } else if child.is_text() {
            let text = child.text().unwrap_or_default().trim();

            if !text.is_empty() {
                output.push_str(&escape_text(text));
            }
        }
    }

    output.push_str("</");
    output.push_str(node.tag_name().name());
    output.push('>');
}

fn escape_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_pain_xml() -> &'static str {
        r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr z="2" a="1">
            <MsgId>MSG-001</MsgId>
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

    #[test]
    fn normalize_removes_irrelevant_whitespace() {
        let normalized = XmlNormalizer::normalize(valid_pain_xml()).expect("valid XML normalizes");

        assert!(normalized.value.contains("<Document"));
        assert!(normalized.value.contains("<MsgId>MSG-001</MsgId>"));
        assert!(!normalized.value.contains("\n    "));
    }

    #[test]
    fn normalize_orders_attributes_deterministically() {
        let normalized = XmlNormalizer::normalize(valid_pain_xml()).expect("valid XML normalizes");

        let attribute_position_a = normalized
            .value
            .find("a=\"1\"")
            .expect("a attribute exists");
        let attribute_position_z = normalized
            .value
            .find("z=\"2\"")
            .expect("z attribute exists");

        assert!(attribute_position_a < attribute_position_z);
    }

    #[test]
    fn normalized_sha256_is_stable() {
        let first = XmlNormalizer::normalized_sha256(valid_pain_xml()).expect("hash is generated");
        let second = XmlNormalizer::normalized_sha256(valid_pain_xml()).expect("hash is generated");

        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn normalize_rejects_broken_xml() {
        let result = XmlNormalizer::normalize("<Document><Broken></Document>");

        assert!(result.is_err());
    }
}
