# iso20022-payment-core

Rust crate for parsing, classifying and validating ISO 20022 payment messages.

## Status

Phase 03 implemented locally: MVP message validation rules for pain, pacs and camt families, full validation API, optional CLI feature, updated fixtures and QA validation across default and optional features.

## Scope

This crate starts as an ISO 20022-aware payment core.

Initial MVP scope:

- XML parsing.
- ISO 20022 namespace detection.
- Message family classification.
- Structural validation.
- MVP message validation rules.
- Validation reports.
- Optional CLI for local inspection and validation.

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

Implemented in Phase 03:

- Validation module under src/validation.
- Common validation helpers for required fields, required attributes, RFC3339 datetime, decimal values, transaction count and control sum.
- Message-level validation for pain.001 and pain.002.
- Message-level validation for pacs.008, pacs.002 and pacs.004.
- Message-level validation for camt.053, camt.054 and camt.056.
- Public validate_full function.
- Validator::validate_full entry point.
- Validation routing by MessageFamily and message kind.
- Optional CLI behind the cli feature.
- CLI inspect command.
- CLI validate command.
- CLI validate --json command.
- Updated pain.001.001.03 fixture with payment information and transactions.
- Validation rules integration tests.
- QA executed with default features and optional cli, observability and streaming features.
- Clippy executed with -D warnings.

Out of initial MVP:

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- Real banking network integration.
- HTTP API.
- Database.
- Worker or queue processing.
- Deep financial validation beyond the MVP rules implemented in Phase 03.

## Supported message families in Phase 03

| Family | Message | Status |
|---|---|---|
| pain | pain.001.001.03 | Parsed, structurally validated and validated with MVP rules |
| pain | pain.002.* | Parsed, structurally validated and validated with MVP rules |
| pacs | pacs.008.001.08 | Parsed, structurally validated and validated with MVP rules |
| pacs | pacs.002.* | Parsed, structurally validated and validated with MVP rules |
| pacs | pacs.004.* | Parsed, structurally validated and validated with MVP rules |
| camt | camt.053.001.02 | Parsed, structurally validated and validated with MVP rules |
| camt | camt.054.* | Parsed, structurally validated and validated with MVP rules |
| camt | camt.056.* | Parsed, structurally validated and validated with MVP rules |

## Basic usage

~~~rust
use iso20022_payment_core::{inspect, validate_basic, validate_full};

let xml = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-001</MsgId>
            <CreDtTm>2026-06-10T15:30:00Z</CreDtTm>
            <NbOfTxs>1</NbOfTxs>
            <CtrlSum>100.00</CtrlSum>
        </GrpHdr>
        <PmtInf>
            <Dbtr>
                <Nm>ACME Payments</Nm>
            </Dbtr>
            <CdtTrfTxInf>
                <PmtId>
                    <EndToEndId>E2E-001</EndToEndId>
                </PmtId>
                <Amt>
                    <InstdAmt Ccy="USD">100.00</InstdAmt>
                </Amt>
                <Cdtr>
                    <Nm>Vendor One</Nm>
                </Cdtr>
            </CdtTrfTxInf>
        </PmtInf>
    </CstmrCdtTrfInitn>
</Document>
"#;

let parsed = inspect(xml)?;
assert_eq!(parsed.message_type.full_name, "pain.001.001.03");
assert_eq!(parsed.message_id(), Some("MSG-001"));

let basic_report = validate_basic(xml);
assert!(basic_report.valid);

let full_report = validate_full(xml);
assert!(full_report.valid);
~~~

## Public API

| Function | Purpose |
|---|---|
| inspect(xml) | Parses XML and returns ParsedMessage. |
| parse_document(xml) | Alias for inspect, kept as public parsing entry point. |
| validate_basic(xml) | Parses and validates basic structure, returning ValidationReport. |
| validate_full(xml) | Parses and validates MVP message rules, returning ValidationReport. |

## Optional CLI

The CLI is available only when the cli feature is enabled.

~~~powershell
cargo run --features cli --bin iso20022-payment-core -- inspect fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate --json fixtures\valid\pain.001.001.03.xml
~~~

Expected valid output:

~~~text
VALID family=pain message_type=pain.001.001.03 message_id=MSG-PAIN-001
~~~

## Project documentation

Additional technical documentation is available in the docs folder.

| Document | Description |
|---|---|
| docs/CRATE_FLOW.md | Explains the internal crate flow from receiving XML to returning a ValidationReport. |
| docs/REVIEWER_GUIDE.md | Short guide for recruiters or technical reviewers explaining project value, scope and architecture. |
| docs/ARCHITECTURE.md | Describes internal modules, design decisions and technical architecture. |

## Project structure

~~~text
iso20022-payment-core/
|-- Cargo.toml
|-- README.md
|-- CHANGELOG.md
|-- LICENSE-MIT
|-- LICENSE-APACHE
|-- docs/
|-- assets/
|   +-- rust_repo.png
|-- examples/
|   +-- basic_usage.rs
|-- fixtures/
|   |-- valid/
|   +-- invalid/
|-- src/
|   |-- bin/
|   |   +-- iso20022_payment_core.rs
|   |-- validation/
|   |   |-- camt.rs
|   |   |-- common.rs
|   |   |-- mod.rs
|   |   |-- pacs.rs
|   |   +-- pain.rs
|   |-- classification.rs
|   |-- error.rs
|   |-- lib.rs
|   |-- model.rs
|   |-- parser.rs
|   |-- report.rs
|   +-- validator.rs
+-- tests/
    |-- integration_classification_test.rs
    |-- integration_validator_test.rs
    +-- validation_rules_test.rs
~~~

## Development

Basic validation commands:

~~~powershell
cargo fmt
cargo fmt --check
cargo check
cargo test
cargo test --features cli
cargo test --features observability
cargo test --features streaming
cargo clippy -- -D warnings
cargo run --example basic_usage
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
~~~

## Current test coverage

Phase 03 includes unit and integration tests for:

- Domain errors.
- Base model.
- Namespace extraction.
- Namespace validation.
- Message identifier parsing.
- Family classification.
- MessageType parsing.
- XML parser.
- Common field extraction.
- Decimal CtrlSum parsing.
- RFC3339 datetime validation.
- NbOfTxs validation.
- ValidationReport accumulation.
- Common validation helpers.
- pain.001 validation rules.
- pain.002 validation rules.
- pacs.008 validation rules.
- pacs.002 validation rules.
- pacs.004 validation rules.
- camt.053 validation rules.
- camt.054 validation rules.
- camt.056 validation rules.
- validate_full routing.
- Valid fixtures.
- Invalid fixtures.
- Basic usage example.
- Optional CLI feature.
- Optional observability feature.
- Optional streaming feature.

## Feature flags

| Feature | Purpose | Status |
|---|---|---|
| xml | XML support for the core parser | Default |
| validation | Structural and MVP rule validation support | Default |
| cli | Optional local command line interface | Optional |
| observability | Optional tracing dependency | Compiles |
| streaming | Optional quick-xml dependency for future streaming support | Compiles |

## License

This project is licensed under either of the following licenses, at your option:

- MIT License
- Apache License 2.0