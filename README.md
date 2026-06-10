# iso20022-payment-core

Rust crate for parsing, classifying and structurally validating ISO 20022 payment messages.

## Status

Phase 01 implemented locally: base ISO 20022 model, domain errors, namespace classification, message family detection, basic MsgId extraction, fixtures and initial ValidationReport.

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

## Supported message families in Phase 01

| Family | Example namespace identifier | Status |
|---|---|---|
| pain | pain.001.001.03 | Basic classification |
| pacs | pacs.008.001.08 | Basic classification |
| camt | camt.053.001.02 | Basic classification |

## Basic usage

```rust
use iso20022_payment_core::{parse_document, validate_basic, MessageFamily};

let xml = r#"
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03">
    <CstmrCdtTrfInitn>
        <GrpHdr>
            <MsgId>MSG-001</MsgId>
        </GrpHdr>
    </CstmrCdtTrfInitn>
</Document>
"#;

let document = parse_document(xml)?;
assert_eq!(document.family, MessageFamily::Pain);
assert_eq!(document.message_type.full_name, "pain.001.001.03");

let report = validate_basic(xml);
assert!(report.valid);
```

## Project documentation

Additional technical documentation is available in the [`docs/`](docs/) folder.

| Document | Description |
|---|---|
| [CRATE_FLOW.md](docs/CRATE_FLOW.md) | Explains the internal crate flow from receiving an XML to returning a ValidationReport. |
| [REVIEWER_GUIDE.md](docs/REVIEWER_GUIDE.md) | Short guide for recruiters or technical reviewers explaining the project value, scope and architecture. |
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | Describes internal modules, design decisions and technical architecture. |

## Project structure

```text
iso20022-payment-core/
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── LICENSE-MIT
├── LICENSE-APACHE
├── docs/
├── fixtures/
│   ├── valid/
│   └── invalid/
├── src/
│   ├── classification.rs
│   ├── error.rs
│   ├── lib.rs
│   ├── model.rs
│   └── report.rs
└── tests/
    └── integration_classification_test.rs
```

## Development

Basic validation commands:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo test
cargo clippy -- -D warnings
```

## Current test coverage

Phase 01 includes unit and integration tests for:

- Domain errors.
- Base model.
- Namespace extraction.
- Namespace validation.
- Message identifier parsing.
- Family classification.
- MessageType parsing.
- Basic MsgId extraction.
- ValidationReport creation.
- Valid fixtures.
- Invalid fixtures.

## License

This project is licensed under either of the following licenses, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)
