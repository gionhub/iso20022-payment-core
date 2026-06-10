# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased] - Phase 01

### Added

- Domain error model in src/error.rs.
- Base ISO 20022 document model in src/model.rs.
- MessageFamily, MessageType and MessageId models.
- Namespace extraction and validation for ISO 20022 XML documents.
- Message identifier extraction from ISO 20022 namespace.
- Family classification for pain, pacs and camt.
- Basic MsgId extraction.
- Initial ValidationReport, ValidationIssue and Severity types.
- Public parse_document function.
- Public validate_basic function.
- Valid fixtures for pain.001.001.03, pacs.008.001.08 and camt.053.001.02.
- Invalid fixtures for malformed XML, unknown namespace and invalid message type.
- Integration classification tests.
- Cargo dependencies: thiserror, roxmltree, serde, serde_json.
- Dev dependency: insta.

### Not included

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- CLI.
- HTTP API.
- Database.
- Worker or queue processing.
- Real banking network integration.

## [0.1.0] - Phase 00

### Added

- Initial Rust library crate.
- Base project structure.
- Initial README.
- Initial CHANGELOG.
- License files in project root.
- Initial docs folder.
- Initial CRATE_FLOW.md.
- Initial REVIEWER_GUIDE.md.
- Initial ARCHITECTURE.md.
- Initial smoke test in src/lib.rs.
- Local Git repository preparation.
