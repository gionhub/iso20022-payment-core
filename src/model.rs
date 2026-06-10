use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Iso20022Document {
    pub raw_xml: String,
    pub namespace: String,
    pub root_element: String,
    pub business_element: Option<String>,
    pub family: MessageFamily,
    pub message_type: MessageType,
    pub message_id: Option<MessageId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageId(pub String);

impl MessageId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageFamily {
    Pain,
    Pacs,
    Camt,
}

impl MessageFamily {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pain => "pain",
            Self::Pacs => "pacs",
            Self::Camt => "camt",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageType {
    pub family: MessageFamily,
    pub message: String,
    pub variant: String,
    pub version: String,
    pub full_name: String,
}

impl MessageType {
    pub fn new(
        family: MessageFamily,
        message: impl Into<String>,
        variant: impl Into<String>,
        version: impl Into<String>,
    ) -> Self {
        let message = message.into();
        let variant = variant.into();
        let version = version.into();
        let full_name = format!("{}.{}.{}.{}", family.as_str(), message, variant, version);

        Self {
            family,
            message,
            variant,
            version,
            full_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Iso20022Document, MessageFamily, MessageId, MessageType};

    #[test]
    fn message_family_returns_iso20022_prefix() {
        assert_eq!(MessageFamily::Pain.as_str(), "pain");
        assert_eq!(MessageFamily::Pacs.as_str(), "pacs");
        assert_eq!(MessageFamily::Camt.as_str(), "camt");
    }

    #[test]
    fn message_id_preserves_value() {
        let message_id = MessageId::new("MSG-001");

        assert_eq!(message_id.as_str(), "MSG-001");
    }

    #[test]
    fn message_type_builds_full_name() {
        let message_type = MessageType::new(MessageFamily::Pain, "001", "001", "03");

        assert_eq!(message_type.family, MessageFamily::Pain);
        assert_eq!(message_type.message, "001");
        assert_eq!(message_type.variant, "001");
        assert_eq!(message_type.version, "03");
        assert_eq!(message_type.full_name, "pain.001.001.03");
    }

    #[test]
    fn iso20022_document_keeps_core_fields() {
        let message_type = MessageType::new(MessageFamily::Pacs, "008", "001", "08");
        let document = Iso20022Document {
            raw_xml: "<Document />".to_string(),
            namespace: "urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08".to_string(),
            root_element: "Document".to_string(),
            business_element: Some("FIToFICstmrCdtTrf".to_string()),
            family: MessageFamily::Pacs,
            message_type,
            message_id: Some(MessageId::new("MSG-002")),
        };

        assert_eq!(document.root_element, "Document");
        assert_eq!(document.family, MessageFamily::Pacs);
        assert_eq!(
            document.business_element.as_deref(),
            Some("FIToFICstmrCdtTrf")
        );
        assert_eq!(
            document.message_id.as_ref().map(MessageId::as_str),
            Some("MSG-002")
        );
    }
}
