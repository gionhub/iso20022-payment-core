use crate::classification::{message_identifier_from_namespace, message_type_from_identifier};
use crate::error::{Iso20022Error, Result};
use crate::model::{CommonFields, MessageId, MessageVersion, ParsedMessage};
use roxmltree::Node;
use rust_decimal::Decimal;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct Iso20022Parser;

impl Iso20022Parser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse(&self, xml: &str) -> Result<ParsedMessage> {
        let document = roxmltree::Document::parse(xml)
            .map_err(|error| Iso20022Error::XmlParse(error.to_string()))?;

        let root = document.root_element();
        let root_name = root.tag_name().name();

        if root_name != "Document" {
            return Err(Iso20022Error::InvalidRootElement(root_name.to_string()));
        }

        let namespace = root
            .tag_name()
            .namespace()
            .map(str::to_string)
            .ok_or_else(|| Iso20022Error::InvalidNamespace("<missing>".to_string()))?;

        let identifier = message_identifier_from_namespace(&namespace)?;
        let message_type = message_type_from_identifier(&identifier)?;
        let version =
            MessageVersion::new(message_type.variant.clone(), message_type.version.clone());
        let business_root = first_business_element_name(root);
        let common_fields = extract_common_fields(root);
        let message_id = common_fields.msg_id.clone().map(MessageId::new);

        Ok(ParsedMessage {
            raw_xml: xml.to_string(),
            namespace,
            root_element: root_name.to_string(),
            business_root: business_root.clone(),
            business_element: business_root,
            family: message_type.family,
            message_type,
            version,
            common_fields,
            message_id,
            node_counts: count_nodes(root),
        })
    }
}

fn first_business_element_name(root: Node<'_, '_>) -> Option<String> {
    root.children()
        .find(|node| node.is_element())
        .map(|node| node.tag_name().name().to_string())
}

fn extract_common_fields(root: Node<'_, '_>) -> CommonFields {
    let ctrl_sum = element_text(root, "CtrlSum");
    let ctrl_sum_decimal = ctrl_sum
        .as_deref()
        .and_then(|value| value.parse::<Decimal>().ok());

    CommonFields {
        msg_id: element_text(root, "MsgId"),
        cre_dt_tm: element_text(root, "CreDtTm"),
        nb_of_txs: element_text(root, "NbOfTxs"),
        ctrl_sum,
        ctrl_sum_decimal,
        initiating_party: extract_initiating_party(root),
    }
}

fn extract_initiating_party(root: Node<'_, '_>) -> Option<String> {
    root.descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "InitgPty")
        .and_then(|node| element_text(node, "Nm"))
}

fn element_text(root: Node<'_, '_>, local_name: &str) -> Option<String> {
    root.descendants()
        .find(|node| node.is_element() && node.tag_name().name() == local_name)
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn count_nodes(root: Node<'_, '_>) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for node in root.descendants().filter(|node| node.is_element()) {
        let name = node.tag_name().name().to_string();
        *counts.entry(name).or_insert(0) += 1;
    }

    counts
}

#[cfg(test)]
mod tests {
    use super::Iso20022Parser;
    use crate::error::Iso20022Error;
    use crate::model::MessageFamily;
    use rust_decimal::Decimal;

    const VALID_PAIN_XML: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-PAIN-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>2</NbOfTxs>
            <CtrlSum>250.75</CtrlSum>
            <InitgPty>
                <Nm>ACME Payments</Nm>
            </InitgPty>
        </GrpHdr>
    </CstmrCdtTrfInitn>
</Document>
"#;

    #[test]
    fn parser_detects_valid_namespace() {
        let parsed = Iso20022Parser::new()
            .parse(VALID_PAIN_XML)
            .expect("valid ISO 20022 XML should parse");

        assert_eq!(
            parsed.namespace,
            "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"
        );
        assert_eq!(parsed.root_element, "Document");
        assert_eq!(parsed.business_root.as_deref(), Some("CstmrCdtTrfInitn"));
        assert_eq!(parsed.business_element.as_deref(), Some("CstmrCdtTrfInitn"));
    }

    #[test]
    fn parser_rejects_invalid_namespace() {
        let xml = r#"
<Document xmlns="urn:unknown">
    <Message />
</Document>
"#;

        let result = Iso20022Parser::new().parse(xml);

        assert_eq!(
            result,
            Err(Iso20022Error::InvalidNamespace("urn:unknown".to_string()))
        );
    }

    #[test]
    fn parser_extracts_message_type_and_version() {
        let parsed = Iso20022Parser::new()
            .parse(VALID_PAIN_XML)
            .expect("valid ISO 20022 XML should parse");

        assert_eq!(parsed.message_type.family, MessageFamily::Pain);
        assert_eq!(parsed.family, MessageFamily::Pain);
        assert_eq!(parsed.message_type.full_name, "pain.001.001.03");
        assert_eq!(parsed.version.as_identifier_suffix(), "001.03");
    }

    #[test]
    fn parser_extracts_common_fields() {
        let parsed = Iso20022Parser::new()
            .parse(VALID_PAIN_XML)
            .expect("valid ISO 20022 XML should parse");

        assert_eq!(parsed.common_fields.msg_id.as_deref(), Some("MSG-PAIN-001"));
        assert_eq!(
            parsed
                .message_id
                .as_ref()
                .map(|message_id| message_id.as_str()),
            Some("MSG-PAIN-001")
        );
        assert_eq!(
            parsed.common_fields.cre_dt_tm.as_deref(),
            Some("2026-06-10T15:30:00Z")
        );
        assert_eq!(parsed.common_fields.nb_of_txs.as_deref(), Some("2"));
        assert_eq!(parsed.common_fields.ctrl_sum.as_deref(), Some("250.75"));
        assert_eq!(
            parsed.common_fields.ctrl_sum_decimal,
            Some(Decimal::new(25075, 2))
        );
        assert_eq!(
            parsed.common_fields.initiating_party.as_deref(),
            Some("ACME Payments")
        );
    }

    #[test]
    fn parser_counts_xml_nodes() {
        let parsed = Iso20022Parser::new()
            .parse(VALID_PAIN_XML)
            .expect("valid ISO 20022 XML should parse");

        assert_eq!(parsed.node_counts.get("Document"), Some(&1));
        assert_eq!(parsed.node_counts.get("GrpHdr"), Some(&1));
        assert_eq!(parsed.node_counts.get("MsgId"), Some(&1));
    }

    #[test]
    fn parser_rejects_malformed_xml() {
        let result = Iso20022Parser::new().parse("<Document>");

        assert!(matches!(result, Err(Iso20022Error::XmlParse(_))));
    }
}
