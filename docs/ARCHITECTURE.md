# Architecture

This document describes the internal architecture of iso20022-payment-core.

## Phase 00 status

Phase 00 creates only the base architecture of the project.

Current structure:

- Cargo.toml defines the crate metadata and initial features.
- src/lib.rs exposes a minimal smoke function.
- docs/ contains internal technical documentation.
- fixtures/ will store valid and invalid ISO 20022 XML samples in future phases.
- examples/ will store usage examples in future phases.
- tests/ will store integration tests in future phases.

## Planned module architecture

Future phases will add modules for:

- Error handling.
- ISO 20022 model.
- Message classification.
- XML parser.
- Validation reports.
- Structural validator.
- Message family validation.
- Optional CLI.
- Optional observability.
- Optional security.
- Optional XML normalization.

## Design decisions

The crate is designed as a reusable Rust library.

It will avoid:

- HTTP API.
- Database.
- Worker or queue processing.
- Runtime XSD validation.
- XMLDSig.
- PKCS12.
- Official C14N.
- Real banking network integration.

## Current limitation

Phase 00 does not implement parser, classifier, validator or ISO 20022 domain model.
