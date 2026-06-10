use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

    pub fn kind(&self) -> String {
        format!("{}.{}", self.family.as_str(), self.message)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageVersion {
    pub variant: String,
    pub version: String,
}

impl MessageVersion {
    pub fn new(variant: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            variant: variant.into(),
            version: version.into(),
        }
    }

    pub fn as_identifier_suffix(&self) -> String {
        format!("{}.{}", self.variant, self.version)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CommonFields {
    pub msg_id: Option<String>,
    pub cre_dt_tm: Option<String>,
    pub nb_of_txs: Option<String>,
    pub ctrl_sum: Option<String>,
    pub ctrl_sum_decimal: Option<Decimal>,
    pub initiating_party: Option<String>,
}

impl CommonFields {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_msg_id(mut self, value: impl Into<String>) -> Self {
        self.msg_id = Some(value.into());
        self
    }

    pub fn with_creation_datetime(mut self, value: impl Into<String>) -> Self {
        self.cre_dt_tm = Some(value.into());
        self
    }

    pub fn has_required_group_header_fields(&self) -> bool {
        self.msg_id
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
            && self
                .cre_dt_tm
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedMessage {
    pub raw_xml: String,
    pub namespace: String,
    pub root_element: String,
    pub business_root: Option<String>,
    pub business_element: Option<String>,
    pub family: MessageFamily,
    pub message_type: MessageType,
    pub version: MessageVersion,
    pub common_fields: CommonFields,
    pub message_id: Option<MessageId>,
    pub node_counts: HashMap<String, usize>,
}

impl ParsedMessage {
    pub fn family(&self) -> MessageFamily {
        self.message_type.family
    }

    pub fn message_id(&self) -> Option<&str> {
        self.common_fields.msg_id.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CommonFields, Iso20022Document, MessageFamily, MessageId, MessageType, MessageVersion,
        ParsedMessage,
    };
    use rust_decimal::Decimal;
    use std::collections::HashMap;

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
    fn message_type_builds_kind() {
        let message_type = MessageType::new(MessageFamily::Pacs, "008", "001", "08");

        assert_eq!(message_type.kind(), "pacs.008");
    }

    #[test]
    fn message_version_builds_identifier_suffix() {
        let version = MessageVersion::new("001", "03");

        assert_eq!(version.as_identifier_suffix(), "001.03");
    }

    #[test]
    fn common_fields_detects_required_group_header_fields() {
        let fields = CommonFields::new()
            .with_msg_id("MSG-001")
            .with_creation_datetime("2026-06-10T15:30:00Z");

        assert!(fields.has_required_group_header_fields());
    }

    #[test]
    fn common_fields_keeps_decimal_amount() {
        let fields = CommonFields {
            ctrl_sum: Some("100.25".to_string()),
            ctrl_sum_decimal: Some(Decimal::new(10025, 2)),
            ..CommonFields::default()
        };

        assert_eq!(fields.ctrl_sum.as_deref(), Some("100.25"));
        assert_eq!(fields.ctrl_sum_decimal, Some(Decimal::new(10025, 2)));
    }

    #[test]
    fn parsed_message_exposes_family_and_message_id() {
        let message_type = MessageType::new(MessageFamily::Pain, "001", "001", "03");
        let parsed = ParsedMessage {
            raw_xml: "<Document />".to_string(),
            namespace: "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03".to_string(),
            root_element: "Document".to_string(),
            business_root: Some("CstmrCdtTrfInitn".to_string()),
            business_element: Some("CstmrCdtTrfInitn".to_string()),
            family: MessageFamily::Pain,
            message_type,
            version: MessageVersion::new("001", "03"),
            common_fields: CommonFields::new().with_msg_id("MSG-001"),
            message_id: Some(MessageId::new("MSG-001")),
            node_counts: HashMap::new(),
        };

        assert_eq!(parsed.family(), MessageFamily::Pain);
        assert_eq!(parsed.message_id(), Some("MSG-001"));
        assert_eq!(parsed.family, MessageFamily::Pain);
        assert_eq!(
            parsed.message_id.as_ref().map(MessageId::as_str),
            Some("MSG-001")
        );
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
