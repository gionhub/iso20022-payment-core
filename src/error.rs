use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum Iso20022Error {
    #[error("xml normalization error: {0}")]
    XmlNormalization(String),
    #[error("security error: {0}")]
    Security(String),
    #[error("I/O error: {0}")]
    Io(String),

    #[error("XML parsing error: {0}")]
    XmlParse(String),

    #[error("Missing root element")]
    MissingRootElement,

    #[error("Invalid root element: expected Document, found {0}")]
    InvalidRootElement(String),

    #[error("Invalid or missing ISO 20022 namespace: {0}")]
    InvalidNamespace(String),

    #[error("Unknown message family: {0}")]
    UnknownFamily(String),

    #[error("Invalid message type: {0}")]
    InvalidMessageType(String),

    #[error("Validation issue: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, Iso20022Error>;

#[cfg(test)]
mod tests {
    use super::Iso20022Error;

    #[test]
    fn invalid_namespace_error_is_readable() {
        let error = Iso20022Error::InvalidNamespace("urn:unknown".to_string());

        assert_eq!(
            error.to_string(),
            "Invalid or missing ISO 20022 namespace: urn:unknown"
        );
    }

    #[test]
    fn invalid_message_type_error_keeps_value() {
        let error = Iso20022Error::InvalidMessageType("pain.invalid".to_string());

        assert_eq!(
            error,
            Iso20022Error::InvalidMessageType("pain.invalid".to_string())
        );
    }
}
