use crate::error::{Iso20022Error, Result};
use crate::model::{Iso20022Document, MessageFamily, MessageId, MessageType};

const ISO20022_NAMESPACE_PREFIX: &str = "urn:iso:std:iso:20022:tech:xsd:";

pub fn extract_namespace(xml: &str) -> Result<String> {
    let document = roxmltree::Document::parse(xml)
        .map_err(|error| Iso20022Error::XmlParse(error.to_string()))?;

    let root = document.root_element();
    let root_name = root.tag_name().name();

    if root_name != "Document" {
        return Err(Iso20022Error::InvalidRootElement(root_name.to_string()));
    }

    root.tag_name()
        .namespace()
        .map(str::to_string)
        .ok_or_else(|| Iso20022Error::InvalidNamespace("<missing>".to_string()))
}

pub fn validate_iso20022_namespace(namespace: &str) -> Result<()> {
    if namespace.starts_with(ISO20022_NAMESPACE_PREFIX) {
        Ok(())
    } else {
        Err(Iso20022Error::InvalidNamespace(namespace.to_string()))
    }
}

pub fn message_identifier_from_namespace(namespace: &str) -> Result<String> {
    validate_iso20022_namespace(namespace)?;

    let identifier = namespace
        .strip_prefix(ISO20022_NAMESPACE_PREFIX)
        .ok_or_else(|| Iso20022Error::InvalidNamespace(namespace.to_string()))?;

    if identifier.is_empty() {
        return Err(Iso20022Error::InvalidMessageType(identifier.to_string()));
    }

    Ok(identifier.to_string())
}

pub fn family_from_identifier(identifier: &str) -> Result<MessageFamily> {
    let family = identifier
        .split('.')
        .next()
        .ok_or_else(|| Iso20022Error::InvalidMessageType(identifier.to_string()))?;

    match family {
        "pain" => Ok(MessageFamily::Pain),
        "pacs" => Ok(MessageFamily::Pacs),
        "camt" => Ok(MessageFamily::Camt),
        other => Err(Iso20022Error::UnknownFamily(other.to_string())),
    }
}

pub fn message_type_from_identifier(identifier: &str) -> Result<MessageType> {
    let mut parts = identifier.split('.');

    let family_part = parts
        .next()
        .ok_or_else(|| Iso20022Error::InvalidMessageType(identifier.to_string()))?;
    let message = parts
        .next()
        .ok_or_else(|| Iso20022Error::InvalidMessageType(identifier.to_string()))?;
    let variant = parts
        .next()
        .ok_or_else(|| Iso20022Error::InvalidMessageType(identifier.to_string()))?;
    let version = parts
        .next()
        .ok_or_else(|| Iso20022Error::InvalidMessageType(identifier.to_string()))?;

    if parts.next().is_some()
        || family_part.is_empty()
        || message.is_empty()
        || variant.is_empty()
        || version.is_empty()
    {
        return Err(Iso20022Error::InvalidMessageType(identifier.to_string()));
    }

    let family = family_from_identifier(identifier)?;

    Ok(MessageType::new(family, message, variant, version))
}

pub fn parse_document(xml: &str) -> Result<Iso20022Document> {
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
    let family = message_type.family;
    let business_element = first_business_element_name(root);
    let message_id = extract_message_id(root);

    Ok(Iso20022Document {
        raw_xml: xml.to_string(),
        namespace,
        root_element: root_name.to_string(),
        business_element,
        family,
        message_type,
        message_id,
    })
}

fn first_business_element_name(root: roxmltree::Node<'_, '_>) -> Option<String> {
    root.children()
        .find(|node| node.is_element())
        .map(|node| node.tag_name().name().to_string())
}

fn extract_message_id(root: roxmltree::Node<'_, '_>) -> Option<MessageId> {
    root.descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "MsgId")
        .and_then(|node| node.text())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(MessageId::new)
}

#[cfg(test)]
mod tests {
    use super::{
        extract_namespace, family_from_identifier, message_identifier_from_namespace,
        message_type_from_identifier, parse_document, validate_iso20022_namespace,
    };
    use crate::error::Iso20022Error;
    use crate::model::MessageFamily;

    const VALID_PAIN_XML: &str = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-PAIN-001</MsgId>
        </GrpHdr>
    </CstmrCdtTrfInitn>
</Document>
"#;

    #[test]
    fn extracts_namespace_from_iso20022_document() {
        let namespace = extract_namespace(VALID_PAIN_XML).expect("namespace should be valid");

        assert_eq!(namespace, "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03");
    }

    #[test]
    fn rejects_unknown_namespace() {
        let result = validate_iso20022_namespace("urn:unknown");

        assert_eq!(
            result,
            Err(Iso20022Error::InvalidNamespace("urn:unknown".to_string()))
        );
    }

    #[test]
    fn rejects_malformed_xml() {
        let result = parse_document("<Document>");

        assert!(matches!(result, Err(Iso20022Error::XmlParse(_))));
    }

    #[test]
    fn extracts_identifier_from_namespace() {
        let identifier =
            message_identifier_from_namespace("urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08")
                .expect("identifier should be valid");

        assert_eq!(identifier, "pacs.008.001.08");
    }

    #[test]
    fn classifies_pain_family() {
        assert_eq!(
            family_from_identifier("pain.001.001.03"),
            Ok(MessageFamily::Pain)
        );
    }

    #[test]
    fn classifies_pacs_family() {
        assert_eq!(
            family_from_identifier("pacs.008.001.08"),
            Ok(MessageFamily::Pacs)
        );
    }

    #[test]
    fn classifies_camt_family() {
        assert_eq!(
            family_from_identifier("camt.053.001.02"),
            Ok(MessageFamily::Camt)
        );
    }

    #[test]
    fn rejects_unknown_family() {
        assert_eq!(
            family_from_identifier("reda.001.001.01"),
            Err(Iso20022Error::UnknownFamily("reda".to_string()))
        );
    }

    #[test]
    fn builds_valid_message_type() {
        let message_type =
            message_type_from_identifier("pacs.008.001.08").expect("message type should be valid");

        assert_eq!(message_type.family, MessageFamily::Pacs);
        assert_eq!(message_type.message, "008");
        assert_eq!(message_type.variant, "001");
        assert_eq!(message_type.version, "08");
        assert_eq!(message_type.full_name, "pacs.008.001.08");
    }

    #[test]
    fn rejects_invalid_message_type() {
        let result = message_type_from_identifier("pain.001");

        assert_eq!(
            result,
            Err(Iso20022Error::InvalidMessageType("pain.001".to_string()))
        );
    }

    #[test]
    fn extracts_basic_message_id() {
        let document = parse_document(VALID_PAIN_XML).expect("document should be valid");

        assert_eq!(
            document
                .message_id
                .as_ref()
                .map(|message_id| message_id.as_str()),
            Some("MSG-PAIN-001")
        );
    }
}
