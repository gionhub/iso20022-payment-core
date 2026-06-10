# iso20022-payment-core

Rust crate for parsing, classifying and structurally validating ISO 20022 payment messages.

## Status

Phase 02 implemented locally: XML parser, structural validator, common field extraction, datetime validation with chrono, decimal amount validation with rust_decimal, valid and invalid fixtures, integration tests and basic usage example.

## Scope

This crate starts as an ISO 20022-aware payment core.

Initial MVP scope:

- XML parsing.
- ISO 20022 namespace detection.
- Message family classification.
- Structural validation.
- Validation reports.

Implemented in Phase 01:

- Domain error model.
- Base ISO 20022 document model.
- ISO 20022 namespace extraction.
- Namespace prefix validation.
- Message identifier extraction from namespace.
- Message family classification for pain, pacs and camt.
- MessageType decomposition.
- Basic MsgId extraction.
- Initial ValidationReport.
- Valid and invalid XML fixtures.
- Unit and integration tests.

Implemented in Phase 02:

- Local XML parser using roxmltree.
- ParsedMessage model with namespace, root element, business root, message type, version and node counts.
- CommonFields model with MsgId, CreDtTm, NbOfTxs, CtrlSum and InitgPty/Nm.
- CtrlSum parsed with rust_decimal.
- CreDtTm validation with chrono RFC3339 parser.
- Accumulated ValidationReport errors and warnings.
- Public inspect function.
- Public parse_document function returning ParsedMessage.
- Public validate_basic function with structural validation.
- Valid fixtures for pain.001.001.03, pacs.008.001.08 and camt.053.001.02.
- Invalid fixtures for malformed XML, unknown namespace, unsupported message, missing required fields, invalid datetime, invalid amount and invalid transaction count.
- Integration validator tests.
- Basic example in examples/basic_usage.rs.
- Optional observability and streaming features compile.

Out of initial MVP:

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- Real banking network integration.
- HTTP API.
- Database.
- Worker or queue processing.
- Deep financial validation.
- CLI.

## Supported message families in Phase 02

| Family | Example namespace identifier | Status |
|---|---|---|
| pain | pain.001.001.03 | Parsed and structurally validated |
| pacs | pacs.008.001.08 | Parsed and structurally validated |
| camt | camt.053.001.02 | Parsed and structurally validated |

## Basic usage

```rust
use iso20022_payment_core::{inspect, validate_basic};

let xml = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>1</NbOfTxs>
            <CtrlSum>100.00</CtrlSum>
        </GrpHdr>
    </CstmrCdtTrfInitn>
</Document>
"#;

let parsed = inspect(xml)?;
assert_eq!(parsed.message_type.full_name, "pain.001.001.03");
assert_eq!(parsed.message_id(), Some("MSG-001"));

let report = validate_basic(xml);
assert!(report.valid);
Public API
Function    Purpose
inspect(xml)    Parses XML and returns ParsedMessage.
parse_document(xml)    Alias for inspect, kept as public parsing entry point.
validate_basic(xml)    Parses and validates the message, returning ValidationReport.
Project documentation

Additional technical documentation is available in the docs/ folder.

Document    Description
CRATE_FLOW.md    Explains the internal crate flow from receiving an XML to returning a ValidationReport.
REVIEWER_GUIDE.md    Short guide for recruiters or technical reviewers explaining the project value, scope and architecture.
ARCHITECTURE.md    Describes internal modules, design decisions and technical architecture.
Project structure
iso20022-payment-core/
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── docs/
├── assets/
│   └── rust_repo.png
├── examples/
│   └── basic_usage.rs
├── fixtures/
│   ├── valid/
│   └── invalid/
├── src/
│   ├── classification.rs
│   ├── error.rs
│   ├── lib.rs
│   ├── model.rs
│   ├── parser.rs
│   ├── report.rs
│   └── validator.rs
└── tests/
    ├── integration_classification_test.rs
    └── integration_validator_test.rs
Development

Basic validation commands:

cargo fmt
cargo fmt --check
cargo check
cargo test
cargo test --features observability
cargo test --features streaming
cargo clippy -- -D warnings
cargo run --example basic_usage
Current test coverage

Phase 02 includes unit and integration tests for:

Domain errors.
Base model.
Namespace extraction.
Namespace validation.
Message identifier parsing.
Family classification.
MessageType parsing.
XML parser.
Common field extraction.
Decimal CtrlSum parsing.
RFC3339 datetime validation.
NbOfTxs validation.
ValidationReport accumulation.
Valid fixtures.
Invalid fixtures.
Basic usage example.
Feature flags
Feature    Purpose    Status
xml    XML support for the core parser    Default
validation    Structural validation support    Default
observability    Optional tracing dependency    Compiles
streaming    Optional quick-xml dependency for future streaming support    Compiles
License

This project is licensed under either of the following licenses, at your option:

MIT License
Apache License 2.0
