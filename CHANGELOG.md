# Changelog

All notable changes to this project will be documented in this file.

## [0.5.0] - 2026-06-15

### Added

- Technical release preparation for crates.io packaging and dry-run validation.
- GitHub Actions workflow for Rust CI.
- Automated formatting check.
- Automated cargo check.
- Automated clippy with warnings denied.
- Automated tests for default and optional features.
- Automated selected feature combination test.
- Automated basic usage example execution.
- Automated hardening usage example execution.
- Future release checklist without productive CD.

### Changed

- Cargo package version updated to 0.5.0.
- Cargo.toml now declares rust-version = "1.85".
- Cargo package metadata now excludes .github/ from the crates.io archive.
- README updated for Phase 05 and release readiness.
- README is now bilingual with English first and Spanish second.
- README now includes the Rust CI badge.
- Project structure now documents .github/workflows/rust.yml.
- Project structure now documents examples/hardening_usage.rs.

### Removed

- Removed unused streaming feature declaration.
- Removed unused optional quick-xml dependency.

### QA

- cargo fmt.
- cargo fmt --check.
- cargo check.
- cargo clippy -- -D warnings.
- cargo package --allow-dirty.
- cargo publish --dry-run --allow-dirty.
- cargo test.
- cargo test --features cli.
- cargo test --features observability.
- cargo test --features security.
- cargo test --features xml_normalization.
- cargo test --features "cli observability security xml_normalization".
- cargo run --example basic_usage.
- cargo run --features "security xml_normalization" --example hardening_usage.

### Notes

- This release includes CI and technical release preparation only.
- CD remains out of scope.
- No new ISO 20022 business logic was added.
- crates.io publication is not executed automatically and still requires explicit manual confirmation.
- Runtime XSD validation, XMLDSig, PKCS#12 and official C14N remain out of scope.

## [0.4.0] - Phase 04

### Added

- Optional observability module under src/observability.rs.
- Tracing subscriber initialization helpers.
- Message spans and structured validation events.
- Optional security module under src/security.rs.
- SHA-256 digest helpers.
- XML SHA-256 helper.
- Fingerprint helper.
- Digest verification with constant-time comparison using subtle.
- SecureBuffer backed by zeroize on drop.
- Optional xml_normalization module under src/xml_normalization.rs.
- Deterministic XML normalization for local hashing and reproducible tests.
- Normalized XML SHA-256 helper.
- Tampering tests for amount, currency, MsgId and broken XML.
- Property tests for arbitrary parser and validator input without panic.
- Fuzz target under fuzz/fuzz_targets/fuzz_parser.rs.
- Criterion benchmark under benches/parser_bench.rs.
- Benchmarks for parse_document, validate_basic, validate_full and security XML SHA-256.
- Plain language benchmark report in docs/BENCHMARKS_PHASE_04.md.

### Changed

- Cargo package version updated to 0.4.0.
- Cargo.toml now declares optional security feature.
- Cargo.toml now declares optional xml_normalization feature.
- Cargo.toml now includes sha2, hex, zeroize and subtle as optional dependencies.
- Cargo.toml now includes tracing and tracing-subscriber for observability.
- Cargo.toml now includes proptest and criterion as dev dependencies.
- README updated for Phase 04.

### QA

- cargo fmt.
- cargo fmt --check.
- cargo check.
- cargo test.
- cargo test --features observability.
- cargo test --features security.
- cargo test --features xml_normalization.
- cargo test --features cli.
- cargo test --features "security xml_normalization observability cli".
- cargo clippy -- -D warnings.
- cargo bench.
- cargo bench --features security.

### Benchmarks

- parse_document_valid_pain.
- validate_basic_valid_pain.
- validate_full_valid_pain.
- security_xml_sha256_valid_pain.

### Fuzzing

- fuzz/Cargo.toml created.
- fuzz/fuzz_targets/fuzz_parser.rs created.
- cargo fuzz run fuzz_parser is a separate validation and must be documented if executed.

### Not included

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- XSD codegen.
- Feature full.
- GitHub Actions.
- HTTP API.
- Database.
- Worker or queue processing.
- Real banking network integration.

## [0.3.0] - Phase 03

### Added

- Validation module under src/validation.
- Common validation helpers for required fields, required attributes, RFC3339 datetime, decimal values, transaction count and control sum.
- Message-level validation for pain.001.
- Message-level validation for pain.002.
- Message-level validation for pacs.008.
- Message-level validation for pacs.002.
- Message-level validation for pacs.004.
- Message-level validation for camt.053.
- Message-level validation for camt.054.
- Message-level validation for camt.056.
- Public validate_full function.
- Validator::validate_full entry point.
- Validation routing by MessageFamily and message kind.
- Optional CLI behind the cli feature.
- CLI inspect command.
- CLI validate command.
- CLI validate --json command.
- Validation rules integration tests.
- Dev dependencies assert_cmd and predicates for CLI testing support.

### Changed

- Cargo package version updated to 0.3.0.
- Cargo.toml now declares optional clap dependency.
- Cargo.toml now declares the optional iso20022-payment-core binary gated by the cli feature.
- pain.001.001.03 valid fixture now includes PmtInf and CdtTrfTxInf blocks that match NbOfTxs and CtrlSum.
- README updated for Phase 03.

### QA

- cargo fmt.
- cargo fmt --check.
- cargo test.
- cargo test --features cli.
- cargo test --features observability.
- cargo clippy -- -D warnings.
- cargo test -- --list.
- Real CLI execution for inspect, validate and validate --json.

### Not included

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- HTTP API.
- Database.
- Worker or queue processing.
- Real banking network integration.

## [0.2.0] - Phase 02

### Added

- XML parser module in src/parser.rs.
- Validator module in src/validator.rs.
- ParsedMessage model with namespace, root element, business root, message type, version and node counts.
- CommonFields model with MsgId, CreDtTm, NbOfTxs, CtrlSum, CtrlSum decimal value and InitgPty/Nm.
- MessageVersion model.
- Public inspect function.
- Public parse_document function returning ParsedMessage.
- Public validate_basic function backed by Validator.
- Structural validation for MsgId.
- Structural validation for CreDtTm using chrono RFC3339 parsing.
- Structural validation for NbOfTxs.
- Structural validation for CtrlSum using rust_decimal.
- Accumulated ValidationReport helpers for errors and warnings.
- Valid fixtures for pain.001.001.03, pacs.008.001.08 and camt.053.001.02.
- Invalid fixtures for malformed XML, unknown namespace, unsupported message, missing required fields, invalid datetime, invalid amount and invalid transaction count.
- Integration validator tests.
- Basic usage example.
- Optional observability feature using tracing.
- Dev dependency proptest for later property tests.

### Changed

- Cargo package version updated to 0.2.0.
- Cargo dependencies updated with chrono and rust_decimal.
- Validation flow now uses the parser and validator modules.
- README updated for Phase 02.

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

## [0.1.0] - Initial crate setup and base classification

### Phase 01 - Added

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

### Phase 01 - Not included

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- CLI.
- HTTP API.
- Database.
- Worker or queue processing.
- Real banking network integration.

### Phase 00 - Added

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
