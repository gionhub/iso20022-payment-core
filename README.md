# iso20022-payment-core

Rust crate for parsing, classifying and structurally validating ISO 20022 payment messages.

## Status

Phase 00 in progress: project structure, documentation base, license files and initial Rust crate setup.

## Scope

This crate starts as an ISO 20022-aware payment core.

Initial MVP scope:

- XML parsing.
- ISO 20022 namespace detection.
- Message family classification.
- Structural validation.
- Validation reports.

Out of initial MVP:

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- Real banking network integration.
- HTTP API.
- Database.
- Worker or queue processing.

## Project documentation

Additional technical documentation is available in the [`docs/`](docs/) folder.

| Document | Description |
|---|---|
| [CRATE_FLOW.md](docs/CRATE_FLOW.md) | Explains the internal crate flow from receiving an XML to returning a ValidationReport. |
| [REVIEWER_GUIDE.md](docs/REVIEWER_GUIDE.md) | Short guide for recruiters or technical reviewers explaining the project value, scope and architecture. |
| [ARCHITECTURE.md](docs/ARCHITECTURE.md) | Describes internal modules, design decisions and technical architecture. |

## Development

Basic validation commands:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo test
```

## License

This project is licensed under either of the following licenses, at your option:

- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)
