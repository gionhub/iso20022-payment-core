# Crate Flow

This document explains how iso20022-payment-core processes an XML message from input to ValidationReport.

## Phase 00 status

Phase 00 only prepares the project structure, documentation base, license files and initial smoke test.

No parser, ISO 20022 model, structural validation, CLI, CI, XMLDSig, PKCS12 or XSD runtime is implemented in this phase.

## Expected future flow

The complete flow will be expanded during Phase 02 and Phase 03.

Planned high level flow:

1. Receive XML input.
2. Parse XML with the selected XML layer.
3. Detect ISO 20022 namespace.
4. Classify message family.
5. Extract basic metadata.
6. Run structural validation.
7. Return ValidationReport.

## Current limitation

This file is intentionally minimal in Phase 00.
