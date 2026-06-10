# Reviewer Guide

This document explains the purpose, value, scope and technical decisions of iso20022-payment-core for recruiters and technical reviewers.

## Project purpose

iso20022-payment-core is a Rust library crate focused on ISO 20022 payment message processing.

The project is designed to show careful domain modeling, safe technical scope and professional Rust project structure.

## Phase 00 status

Phase 00 creates the project base:

- Rust library crate.
- Root license files.
- Initial README.
- Initial CHANGELOG.
- Internal documentation folder.
- Initial smoke test.
- Local Git preparation.

## What this project will demonstrate

Future phases will demonstrate:

- XML message inspection.
- ISO 20022 namespace detection.
- Message family classification.
- Structural validation.
- Clear validation reports.
- Optional CLI usage.
- Optional hardening and observability.

## Explicit non-goals

This project does not implement in the MVP:

- Runtime XSD validation.
- XMLDSig.
- PKCS12.
- Official C14N.
- Real banking network integration.
- HTTP API.
- Database.
- Worker or queue processing.

## Reviewer note

The project is intentionally built phase by phase.

Phase 00 is not expected to contain ISO 20022 business logic yet.
