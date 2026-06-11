//! Optional observability helpers for ISO 20022 parsing and validation.
//!
//! This module is enabled with the `observability` feature.
//! It provides lightweight tracing spans and events without changing
//! the public validation behavior of the crate.

use tracing::{Span, info, info_span};
use tracing_subscriber::EnvFilter;

pub fn init_subscriber() -> crate::Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();

    Ok(())
}

pub fn init_json_subscriber() -> crate::Result<()> {
    let _ = tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();

    Ok(())
}

pub fn message_span(
    trace_id: &str,
    message_id: Option<&str>,
    family: Option<&str>,
    message_type: Option<&str>,
) -> Span {
    info_span!(
        "iso20022_message",
        trace_id = %trace_id,
        message_id = %message_id.unwrap_or("unknown"),
        family = %family.unwrap_or("unknown"),
        message_type = %message_type.unwrap_or("unknown")
    )
}

pub fn record_validation_start(trace_id: &str) {
    info!(trace_id = %trace_id, "iso20022 validation started");
}

pub fn record_validation_finish(trace_id: &str, valid: bool, errors: usize, warnings: usize) {
    info!(
        trace_id = %trace_id,
        valid = valid,
        errors = errors,
        warnings = warnings,
        "iso20022 validation finished"
    );
}

pub fn record_namespace_detected(trace_id: &str, namespace: &str) {
    info!(
        trace_id = %trace_id,
        namespace = %namespace,
        "iso20022 namespace detected"
    );
}

pub fn record_message_detected(trace_id: &str, family: &str, message_type: &str) {
    info!(
        trace_id = %trace_id,
        family = %family,
        message_type = %message_type,
        "iso20022 message detected"
    );
}

pub fn record_validation_error(trace_id: &str, field: &str, message: &str) {
    info!(
        trace_id = %trace_id,
        field = %field,
        message = %message,
        "iso20022 validation error"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_span_is_created_with_context() {
        let span = message_span(
            "trace-001",
            Some("MSG-001"),
            Some("pain"),
            Some("pain.001.001.03"),
        );

        let _entered = span.enter();
        record_namespace_detected(
            "trace-001",
            "urn:iso:std:iso:20022:tech:xsd:pain.001.001.03",
        );
        record_message_detected("trace-001", "pain", "pain.001.001.03");
        record_validation_start("trace-001");
        record_validation_finish("trace-001", true, 0, 0);
    }

    #[test]
    fn subscriber_initializers_return_ok() {
        assert!(init_subscriber().is_ok());
        assert!(init_json_subscriber().is_ok());
    }
}
