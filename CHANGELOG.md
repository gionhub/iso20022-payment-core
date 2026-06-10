
Changelog

All notable changes to this project will be documented in this file.

[Unreleased] - Phase 02
Added
XML parser module in src/parser.rs.
Validator module in src/validator.rs.
ParsedMessage model with namespace, root element, business root, message type, version and node counts.
CommonFields model with MsgId, CreDtTm, NbOfTxs, CtrlSum, CtrlSum decimal value and InitgPty/Nm.
MessageVersion model.
Public inspect function.
Public parse_document function returning ParsedMessage.
Public validate_basic function backed by Validator.
Structural validation for MsgId.
Structural validation for CreDtTm using chrono RFC3339 parsing.
Structural validation for NbOfTxs.
Structural validation for CtrlSum using rust_decimal.
Accumulated ValidationReport helpers for errors and warnings.
Valid fixtures for pain.001.001.03, pacs.008.001.08 and camt.053.001.02.
Invalid fixtures for malformed XML, unknown namespace, unsupported message, missing required fields, invalid datetime, invalid amount and invalid transaction count.
Integration validator tests.
Basic usage example.
Optional observability feature using tracing.
Optional streaming feature using quick-xml.
Dev dependency proptest for later property tests.
Changed
Cargo package version updated to 0.2.0.
Cargo dependencies updated with chrono and rust_decimal.
Validation flow now uses the parser and validator modules.
README updated for Phase 02.
Not included
Runtime XSD validation.
XMLDSig.
PKCS#12.
Official C14N.
CLI.
HTTP API.
Database.
Worker or queue processing.
Real banking network integration.
[Unreleased] - Phase 01
Added
Domain error model in src/error.rs.
Base ISO 20022 document model in src/model.rs.
MessageFamily, MessageType and MessageId models.
Namespace extraction and validation for ISO 20022 XML documents.
Message identifier extraction from ISO 20022 namespace.
Family classification for pain, pacs and camt.
Basic MsgId extraction.
Initial ValidationReport, ValidationIssue and Severity types.
Public parse_document function.
Public validate_basic function.
Valid fixtures for pain.001.001.03, pacs.008.001.08 and camt.053.001.02.
Invalid fixtures for malformed XML, unknown namespace and invalid message type.
Integration classification tests.
Cargo dependencies: thiserror, roxmltree, serde, serde_json.
Dev dependency: insta.
Not included
Runtime XSD validation.
XMLDSig.
PKCS#12.
Official C14N.
CLI.
HTTP API.
Database.
Worker or queue processing.
Real banking network integration.
[0.1.0] - Phase 00
Added
Initial Rust library crate.
Base project structure.
Initial README.
Initial CHANGELOG.
License files in project root.
Initial docs folder.
Initial CRATE_FLOW.md.
Initial REVIEWER_GUIDE.md.
Initial ARCHITECTURE.md.
Initial smoke test in src/lib.rs.
Local Git repository preparation.
