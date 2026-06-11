<a id="readme-top"></a>

<div align="center">

[![Rust](https://img.shields.io/badge/Rust-2024-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Crate](https://img.shields.io/badge/Library-Crate-8B4513?style=for-the-badge)](#scope-en)
[![ISO 20022](https://img.shields.io/badge/ISO-20022-316192?style=for-the-badge)](#supported-message-families-in-phase-05-en)
[![Phase](https://img.shields.io/badge/Phase-05_CI-2ea44f?style=for-the-badge)](#status-en)
[![CI](https://img.shields.io/badge/GitHub_Actions-Rust_CI-2088ff?style=for-the-badge&logo=githubactions&logoColor=white)](#github-actions-en)
[![CLI](https://img.shields.io/badge/Feature-cli_optional-5f4b8b?style=for-the-badge)](#optional-cli-en)
[![Security](https://img.shields.io/badge/Feature-security_optional-b7410e?style=for-the-badge)](#security-usage-en)
[![License](https://img.shields.io/badge/license-MIT_OR_Apache--2.0-green?style=for-the-badge)](#license-en)

![Rust CI](https://github.com/gionhub/iso20022-payment-core/actions/workflows/rust.yml/badge.svg)

<p align="center">
  <img
    src="assets/rust_repo.png"
    alt="Rust crate visual banner"
    width="720"
  />
</p>

<h1 align="center">iso20022-payment-core</h1>

<p align="center">
  Rust crate for parsing, classifying and validating ISO 20022 payment messages.
  <br />
  Crate Rust para parsear, clasificar y validar mensajes de pago ISO 20022.
</p>

<p align="center">
  Go to:
  <a href="#english"><strong>English</strong></a>
  |
  <a href="#Español"><strong>Español</strong></a>
</p>

</div>

---


<a id="english"></a>

## English

<details>
<summary><strong>English table of contents</strong></summary>

- [English](#english)
  - [Status](#status)
  - [Scope](#scope)
  - [Supported message families in Phase 05](#supported-message-families-in-phase-05)
  - [Basic usage](#basic-usage)
  - [Security usage](#security-usage)
  - [XML normalization usage](#xml-normalization-usage)
  - [Public API](#public-api)
  - [Optional CLI](#optional-cli)
  - [Project documentation](#project-documentation)
  - [Project structure](#project-structure)
  - [Development](#development)
  - [GitHub Actions](#github-actions)
  - [Current test coverage](#current-test-coverage)
  - [Benchmarks](#benchmarks)
  - [Feature flags](#feature-flags)
  - [Future release checklist](#future-release-checklist)
  - [License](#license)
- [Contact](#contact)
- [Español](#Español)
  - [Estado](#estado)
  - [Alcance](#alcance)
  - [Familias de mensajes soportadas en Fase 05](#familias-de-mensajes-soportadas-en-fase-05)
  - [Uso basico](#uso-basico)
  - [Uso de seguridad](#uso-de-seguridad)
  - [Uso de XML normalization](#uso-de-xml-normalization)
  - [API publica](#api-publica)
  - [CLI opcional](#cli-opcional)
  - [Documentacion del proyecto](#documentacion-del-proyecto)
  - [Estructura del proyecto](#estructura-del-proyecto)
  - [Desarrollo](#desarrollo)
  - [GitHub Actions](#github-actions-1)
  - [Cobertura actual de pruebas](#cobertura-actual-de-pruebas)
  - [Benchmarks](#benchmarks-1)
  - [Feature flags](#feature-flags-1)
  - [Checklist de release futuro](#checklist-de-release-futuro)
  - [Licencia](#licencia)
- [Contacto](#contacto)

</details>

---

<a id="status-en"></a>

### Status

Phase 05 implemented locally: GitHub Actions workflow for automated Rust CI, local QA validation, feature-based tests, example execution and future release preparation without productive CD.

Phase 04 remains part of the implemented core: hardening, optional observability, lightweight security, SHA-256, fingerprint, SecureBuffer with zeroize, secure digest comparison with subtle, deterministic xml_normalization, tampering tests, property tests, fuzz target and optional benchmarks.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="scope-en"></a>

### Scope

This crate starts as an ISO 20022-aware payment core.

Initial MVP scope:

- XML parsing.
- ISO 20022 namespace detection.
- Message family classification.
- Structural validation.
- MVP message validation rules.
- Validation reports.
- Optional CLI for local inspection and validation.
- Optional observability.
- Optional lightweight security helpers.
- Optional deterministic XML normalization for local hashing and tests.
- Automated QA with GitHub Actions.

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

Implemented in Phase 04:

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

Implemented in Phase 05:

- GitHub Actions workflow under .github/workflows/rust.yml.
- Rust CI triggered on push and pull_request to main.
- Automated format validation with cargo fmt --check.
- Automated cargo check.
- Automated clippy with warnings denied.
- Automated test execution for default features.
- Automated test execution for cli, observability, security and xml_normalization.
- Automated test execution for selected features together.
- Automated example execution for basic_usage.
- Automated example execution for hardening_usage.
- Future release checklist prepared without productive CD or automatic crates.io publication.

Important xml_normalization note:

xml_normalization is not official XML C14N and must not be used as a productive XMLDSig canonicalization layer.

Out of initial MVP:

- Runtime XSD validation.
- XMLDSig.
- PKCS#12.
- Official C14N.
- XSD codegen.
- Feature full.
- Real banking network integration.
- HTTP API.
- Database.
- Worker or queue processing.
- Deep financial validation beyond the MVP rules implemented in Phase 03.
- Productive CD.
- Automatic crates.io publication.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="supported-message-families-in-phase-05-en"></a>

### Supported message families in Phase 05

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

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="basic-usage-en"></a>

### Basic usage

```rust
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
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="security-usage-en"></a>

### Security usage

Available with the security feature.

```rust
use iso20022_payment_core::security::Digest;

let xml = "<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.001.001.03\"></Document>";

let digest = Digest::xml_sha256(xml);
let same_digest = Digest::xml_sha256(xml);

Digest::verify(&digest, &same_digest)?;
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="xml-normalization-usage-en"></a>

### XML normalization usage

Available with the xml_normalization feature.

```rust
use iso20022_payment_core::xml_normalization::XmlNormalizer;

let xml = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn /></Document>"#;

let normalized = XmlNormalizer::normalize(xml)?;
let digest = XmlNormalizer::normalized_sha256(xml)?;

assert!(!normalized.value.is_empty());
assert_eq!(digest.len(), 64);
```

xml_normalization is deterministic for local hashing and tests, but it is not official XML C14N.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="public-api-en"></a>

### Public API

| Function | Purpose |
|---|---|
| inspect(xml) | Parses XML and returns ParsedMessage. |
| parse_document(xml) | Alias for inspect, kept as public parsing entry point. |
| validate_basic(xml) | Parses and validates basic structure, returning ValidationReport. |
| validate_full(xml) | Parses and validates MVP message rules, returning ValidationReport. |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="optional-cli-en"></a>

### Optional CLI

The CLI is available only when the cli feature is enabled.

```powershell
cargo run --features cli --bin iso20022-payment-core -- inspect fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate --json fixtures\valid\pain.001.001.03.xml
```

Expected valid output:

```text
VALID family=pain message_type=pain.001.001.03 message_id=MSG-PAIN-001
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="project-documentation-en"></a>

### Project documentation

Additional technical documentation is available in the docs folder.

| Document | Description |
|---|---|
| docs/CRATE_FLOW.md | Explains the internal crate flow from receiving XML to returning a ValidationReport. |
| docs/REVIEWER_GUIDE.md | Short guide for recruiters or technical reviewers explaining project value, scope and architecture. |
| docs/ARCHITECTURE.md | Describes internal modules, design decisions and technical architecture. |
| docs/BENCHMARKS_PHASE_04.md | Explains Phase 04 benchmark results in plain language. |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="project-structure-en"></a>

### Project structure

```text
iso20022-payment-core/
|-- .github/
|   +-- workflows/
|       +-- rust.yml
|-- Cargo.toml
|-- README.md
|-- CHANGELOG.md
|-- LICENSE-MIT
|-- LICENSE-APACHE
|-- benches/
|   +-- parser_bench.rs
|-- docs/
|   |-- ARCHITECTURE.md
|   |-- BENCHMARKS_PHASE_04.md
|   |-- CRATE_FLOW.md
|   +-- REVIEWER_GUIDE.md
|-- assets/
|   +-- rust_repo.png
|-- examples/
|   |-- basic_usage.rs
|   +-- hardening_usage.rs
|-- fixtures/
|   |-- valid/
|   +-- invalid/
|-- fuzz/
|   |-- Cargo.toml
|   +-- fuzz_targets/
|       +-- fuzz_parser.rs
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
|   |-- observability.rs
|   |-- parser.rs
|   |-- report.rs
|   |-- security.rs
|   |-- validator.rs
|   +-- xml_normalization.rs
+-- tests/
    |-- integration_classification_test.rs
    |-- integration_validator_test.rs
    |-- proptest_xml.rs
    |-- tampering_tests.rs
    +-- validation_rules_test.rs
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="development-en"></a>

### Development

Basic validation commands:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
cargo test --features cli
cargo test --features observability
cargo test --features security
cargo test --features xml_normalization
cargo test --features "cli observability security xml_normalization"
cargo run --example basic_usage
cargo run --features "security xml_normalization" --example hardening_usage
cargo bench
cargo bench --features security
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
```

Optional fuzzing validation:

```powershell
cargo install cargo-fuzz
cargo fuzz run fuzz_parser
```

cargo fuzz is separate from cargo test and cargo bench.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="github-actions-en"></a>

### GitHub Actions

The project includes Rust CI in .github/workflows/rust.yml.

The workflow runs on push and pull_request to main.

CI jobs:

| Job | Purpose |
|---|---|
| Format | Runs cargo fmt --check. |
| Check | Runs cargo check --all-targets. |
| Clippy | Runs clippy for default and selected features with warnings denied. |
| Test | Runs tests for default and optional features. |
| Examples | Runs basic_usage and hardening_usage examples. |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="current-test-coverage-en"></a>

### Current test coverage

Phase 05 keeps the Phase 04 unit, integration, tampering and property test coverage, and adds automated CI execution for:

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
- Hardening usage example.
- Optional CLI feature.
- Optional observability feature.
- Optional streaming feature.
- Optional security feature.
- Optional xml_normalization feature.
- SHA-256 digest stability.
- Constant-time digest verification.
- SecureBuffer API.
- Deterministic XML normalization.
- Tampering by amount.
- Tampering by currency.
- Tampering by MsgId.
- Broken XML controlled error.
- Arbitrary parser inputs without panic.
- Arbitrary validator inputs without panic.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="benchmarks-en"></a>

### Benchmarks

Criterion benchmarks are available with:

```powershell
cargo bench
cargo bench --features security
```

Current benchmark coverage:

- parse_document over a valid pain.001 sample.
- validate_basic over a valid pain.001 sample.
- validate_full over a valid pain.001 sample.
- XML SHA-256 hashing over a valid pain.001 sample when security is enabled.

Latest local Phase 04 benchmark summary:

| Benchmark | Approx result |
|---|---:|
| parse_document_valid_pain | 12.949 us |
| validate_basic_valid_pain | 13.675 us |
| validate_full_valid_pain | 24.460 us |
| security_xml_sha256_valid_pain | 4.2974 us |

A plain language explanation of these results is available in docs/BENCHMARKS_PHASE_04.md.

Criterion reports are generated locally under target/criterion and are not versioned.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="feature-flags-en"></a>

### Feature flags

| Feature | Purpose | Status |
|---|---|---|
| xml | XML support for the core parser | Default |
| validation | Structural and MVP rule validation support | Default |
| cli | Optional local command line interface | Optional |
| observability | Optional tracing integration | Optional |
| streaming | Optional quick-xml dependency for future streaming support | Optional |
| security | Optional SHA-256, fingerprint, SecureBuffer and subtle verification | Optional |
| xml_normalization | Optional deterministic XML normalization, not official C14N | Optional |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="future-release-checklist-en"></a>

### Future release checklist

Not required for Phase 05 closure, but prepared for a future release:

- README complete.
- CHANGELOG updated.
- Licenses present.
- SemVer version reviewed.
- CI green.
- cargo package validated.
- cargo publish --dry-run validated.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="license-en"></a>

### License

This project is licensed under either of the following licenses, at your option:

- MIT License
- Apache License 2.0

---

## Contact

Technical Lead:

```text
Ing. Elmer Nelson Saucedo Lopez
AI Software Developer | Python Backend | RAG, NLP, PostgreSQL & Automation | Rust Backend Projects
Project type: Professional technical portfolio Rust crate
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<a id="Español"></a>

## Español

<details>
<summary><strong>Tabla de contenidos en Español</strong></summary>

- [English](#english)
  - [Status](#status)
  - [Scope](#scope)
  - [Supported message families in Phase 05](#supported-message-families-in-phase-05)
  - [Basic usage](#basic-usage)
  - [Security usage](#security-usage)
  - [XML normalization usage](#xml-normalization-usage)
  - [Public API](#public-api)
  - [Optional CLI](#optional-cli)
  - [Project documentation](#project-documentation)
  - [Project structure](#project-structure)
  - [Development](#development)
  - [GitHub Actions](#github-actions)
  - [Current test coverage](#current-test-coverage)
  - [Benchmarks](#benchmarks)
  - [Feature flags](#feature-flags)
  - [Future release checklist](#future-release-checklist)
  - [License](#license)
- [Contact](#contact)
- [Español](#Español)
  - [Estado](#estado)
  - [Alcance](#alcance)
  - [Familias de mensajes soportadas en Fase 05](#familias-de-mensajes-soportadas-en-fase-05)
  - [Uso basico](#uso-basico)
  - [Uso de seguridad](#uso-de-seguridad)
  - [Uso de XML normalization](#uso-de-xml-normalization)
  - [API publica](#api-publica)
  - [CLI opcional](#cli-opcional)
  - [Documentacion del proyecto](#documentacion-del-proyecto)
  - [Estructura del proyecto](#estructura-del-proyecto)
  - [Desarrollo](#desarrollo)
  - [GitHub Actions](#github-actions-1)
  - [Cobertura actual de pruebas](#cobertura-actual-de-pruebas)
  - [Benchmarks](#benchmarks-1)
  - [Feature flags](#feature-flags-1)
  - [Checklist de release futuro](#checklist-de-release-futuro)
  - [Licencia](#licencia)
- [Contacto](#contacto)

</details>

---

<a id="estado-es"></a>

### Estado

Fase 05 implementada localmente: workflow de GitHub Actions para Rust CI automatizado, validacion local QA, pruebas por features, ejecucion de ejemplos y preparacion de release futuro sin CD productivo.

Fase 04 sigue como parte del core implementado: hardening, observabilidad opcional, seguridad ligera, SHA-256, fingerprint, SecureBuffer con zeroize, comparacion segura de digest con subtle, xml_normalization deterministica, pruebas de manipulacion, pruebas de propiedades, fuzz target y benchmarks opcionales.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="alcance-es"></a>

### Alcance

Este crate inicia como un nucleo de pagos compatible con ISO 20022.

Alcance inicial del MVP:

- Parseo XML.
- Deteccion de namespace ISO 20022.
- Clasificacion de familia de mensaje.
- Validacion estructural.
- Reglas MVP de validacion de mensajes.
- Reportes de validacion.
- CLI opcional para inspeccion y validacion local.
- Observabilidad opcional.
- Ayudantes opcionales de seguridad ligera.
- Normalizacion XML deterministica opcional para hashing local y pruebas.
- QA automatizado con GitHub Actions.

Implementado en Fase 01:

- Modelo de errores de dominio.
- Modelo base de documento ISO 20022.
- Extraccion de namespace ISO 20022.
- Validacion de prefijo de namespace.
- Extraccion de identificador de mensaje desde namespace.
- Clasificacion de familias pain, pacs y camt.
- Descomposicion de MessageType.
- Extraccion basica de MsgId.
- ValidationReport inicial.
- Fixtures XML validos e invalidos.
- Pruebas unitarias e integracion.

Implementado en Fase 02:

- Parser XML local usando roxmltree.
- Modelo ParsedMessage con namespace, root element, business root, message type, version y conteo de nodos.
- Modelo CommonFields con MsgId, CreDtTm, NbOfTxs, CtrlSum e InitgPty/Nm.
- CtrlSum parseado con rust_decimal.
- Validacion CreDtTm con parser RFC3339 de chrono.
- Errores y warnings acumulados en ValidationReport.
- Funcion publica inspect.
- Funcion publica parse_document que retorna ParsedMessage.
- Funcion publica validate_basic con validacion estructural.
- Fixtures validos para pain.001.001.03, pacs.008.001.08 y camt.053.001.02.
- Fixtures invalidos para XML mal formado, namespace desconocido, mensaje no soportado, campos requeridos faltantes, datetime invalido, monto invalido y conteo de transacciones invalido.
- Pruebas de integracion del validador.
- Ejemplo basico en examples/basic_usage.rs.
- Features opcionales observability y streaming compilan.

Implementado en Fase 03:

- Modulo de validacion bajo src/validation.
- Ayudantes comunes de validacion para campos requeridos, atributos requeridos, datetime RFC3339, valores decimales, conteo de transacciones y suma de control.
- Validacion por mensaje para pain.001 y pain.002.
- Validacion por mensaje para pacs.008, pacs.002 y pacs.004.
- Validacion por mensaje para camt.053, camt.054 y camt.056.
- Funcion publica validate_full.
- Punto de entrada Validator::validate_full.
- Enrutamiento de validacion por MessageFamily y tipo de mensaje.
- CLI opcional bajo feature cli.
- Comando CLI inspect.
- Comando CLI validate.
- Comando CLI validate --json.
- Fixture pain.001.001.03 actualizado con informacion de pago y transacciones.
- Pruebas de integracion de reglas de validacion.
- QA ejecutado con features default y features opcionales cli, observability y streaming.
- Clippy ejecutado con -D warnings.

Implementado en Fase 04:

- Modulo opcional de observabilidad bajo src/observability.rs.
- Ayudantes de inicializacion de tracing subscriber.
- Spans de mensaje y eventos estructurados de validacion.
- Modulo opcional de seguridad bajo src/security.rs.
- Ayudantes SHA-256.
- Ayudante XML SHA-256.
- Ayudante de fingerprint.
- Verificacion de digest con comparacion de tiempo constante usando subtle.
- SecureBuffer respaldado por zeroize en drop.
- Modulo opcional xml_normalization bajo src/xml_normalization.rs.
- Normalizacion XML deterministica para hashing local y pruebas reproducibles.
- Ayudante normalized XML SHA-256.
- Pruebas de manipulacion por monto, moneda, MsgId y XML roto.
- Pruebas de propiedades para entradas arbitrarias del parser y validador sin panic.
- Fuzz target bajo fuzz/fuzz_targets/fuzz_parser.rs.
- Benchmark Criterion bajo benches/parser_bench.rs.
- Benchmarks para parse_document, validate_basic, validate_full y XML SHA-256 de seguridad.

Implementado en Fase 05:

- Workflow GitHub Actions bajo .github/workflows/rust.yml.
- Rust CI ejecutado en push y pull_request hacia main.
- Validacion automatica de formato con cargo fmt --check.
- Cargo check automatizado.
- Clippy automatizado con warnings denegados.
- Ejecucion automatica de pruebas con features default.
- Ejecucion automatica de pruebas con cli, observability, security y xml_normalization.
- Ejecucion automatica de pruebas con features seleccionadas en conjunto.
- Ejecucion automatica del ejemplo basic_usage.
- Ejecucion automatica del ejemplo hardening_usage.
- Checklist de release futuro preparado sin CD productivo ni publicacion automatica en crates.io.

Nota importante sobre xml_normalization:

xml_normalization no es XML C14N oficial y no debe usarse como capa productiva de canonicalizacion XMLDSig.

Fuera del MVP inicial:

- Validacion XSD runtime.
- XMLDSig.
- PKCS#12.
- C14N oficial.
- XSD codegen.
- Feature full.
- Integracion bancaria real.
- API HTTP.
- Base de datos.
- Workers o colas.
- Validacion financiera profunda mas alla de las reglas MVP implementadas en Fase 03.
- CD productivo.
- Publicacion automatica en crates.io.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="familias-de-mensajes-soportadas-en-fase-05-es"></a>

### Familias de mensajes soportadas en Fase 05

| Familia | Mensaje | Estado |
|---|---|---|
| pain | pain.001.001.03 | Parseado, validado estructuralmente y validado con reglas MVP |
| pain | pain.002.* | Parseado, validado estructuralmente y validado con reglas MVP |
| pacs | pacs.008.001.08 | Parseado, validado estructuralmente y validado con reglas MVP |
| pacs | pacs.002.* | Parseado, validado estructuralmente y validado con reglas MVP |
| pacs | pacs.004.* | Parseado, validado estructuralmente y validado con reglas MVP |
| camt | camt.053.001.02 | Parseado, validado estructuralmente y validado con reglas MVP |
| camt | camt.054.* | Parseado, validado estructuralmente y validado con reglas MVP |
| camt | camt.056.* | Parseado, validado estructuralmente y validado con reglas MVP |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="uso-basico-es"></a>

### Uso basico

```rust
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
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="uso-de-seguridad-es"></a>

### Uso de seguridad

Disponible con la feature security.

```rust
use iso20022_payment_core::security::Digest;

let xml = "<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:pain.001.001.03\"></Document>";

let digest = Digest::xml_sha256(xml);
let same_digest = Digest::xml_sha256(xml);

Digest::verify(&digest, &same_digest)?;
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="uso-de-xml-normalization-es"></a>

### Uso de XML normalization

Disponible con la feature xml_normalization.

```rust
use iso20022_payment_core::xml_normalization::XmlNormalizer;

let xml = r#"<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pain.001.001.03"><CstmrCdtTrfInitn /></Document>"#;

let normalized = XmlNormalizer::normalize(xml)?;
let digest = XmlNormalizer::normalized_sha256(xml)?;

assert!(!normalized.value.is_empty());
assert_eq!(digest.len(), 64);
```

xml_normalization es deterministica para hashing local y pruebas, pero no es XML C14N oficial.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="api-publica-es"></a>

### API publica

| Funcion | Proposito |
|---|---|
| inspect(xml) | Parsea XML y retorna ParsedMessage. |
| parse_document(xml) | Alias de inspect, conservado como punto publico de parseo. |
| validate_basic(xml) | Parsea y valida estructura basica, retornando ValidationReport. |
| validate_full(xml) | Parsea y valida reglas MVP de mensaje, retornando ValidationReport. |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="cli-opcional-es"></a>

### CLI opcional

La CLI esta disponible solo cuando la feature cli esta habilitada.

```powershell
cargo run --features cli --bin iso20022-payment-core -- inspect fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
cargo run --features cli --bin iso20022-payment-core -- validate --json fixtures\valid\pain.001.001.03.xml
```

Salida valida esperada:

```text
VALID family=pain message_type=pain.001.001.03 message_id=MSG-PAIN-001
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="documentacion-del-proyecto-es"></a>

### Documentacion del proyecto

La documentacion tecnica adicional esta disponible en la carpeta docs.

| Documento | Descripcion |
|---|---|
| docs/CRATE_FLOW.md | Explica el flujo interno del crate desde recibir XML hasta retornar ValidationReport. |
| docs/REVIEWER_GUIDE.md | Guia corta para reclutadores o revisores tecnicos sobre valor, alcance y arquitectura del proyecto. |
| docs/ARCHITECTURE.md | Describe modulos internos, decisiones de diseño y arquitectura tecnica. |
| docs/BENCHMARKS_PHASE_04.md | Explica resultados de benchmark de Fase 04 en lenguaje sencillo. |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="estructura-del-proyecto-es"></a>

### Estructura del proyecto

```text
iso20022-payment-core/
|-- .github/
|   +-- workflows/
|       +-- rust.yml
|-- Cargo.toml
|-- README.md
|-- CHANGELOG.md
|-- LICENSE-MIT
|-- LICENSE-APACHE
|-- benches/
|   +-- parser_bench.rs
|-- docs/
|   |-- ARCHITECTURE.md
|   |-- BENCHMARKS_PHASE_04.md
|   |-- CRATE_FLOW.md
|   +-- REVIEWER_GUIDE.md
|-- assets/
|   +-- rust_repo.png
|-- examples/
|   |-- basic_usage.rs
|   +-- hardening_usage.rs
|-- fixtures/
|   |-- valid/
|   +-- invalid/
|-- fuzz/
|   |-- Cargo.toml
|   +-- fuzz_targets/
|       +-- fuzz_parser.rs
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
|   |-- observability.rs
|   |-- parser.rs
|   |-- report.rs
|   |-- security.rs
|   |-- validator.rs
|   +-- xml_normalization.rs
+-- tests/
    |-- integration_classification_test.rs
    |-- integration_validator_test.rs
    |-- proptest_xml.rs
    |-- tampering_tests.rs
    +-- validation_rules_test.rs
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="desarrollo-es"></a>

### Desarrollo

Comandos basicos de validacion:

```powershell
cargo fmt
cargo fmt --check
cargo check
cargo clippy -- -D warnings
cargo test
cargo test --features cli
cargo test --features observability
cargo test --features security
cargo test --features xml_normalization
cargo test --features "cli observability security xml_normalization"
cargo run --example basic_usage
cargo run --features "security xml_normalization" --example hardening_usage
cargo bench
cargo bench --features security
cargo run --features cli --bin iso20022-payment-core -- validate fixtures\valid\pain.001.001.03.xml
```

Validacion opcional de fuzzing:

```powershell
cargo install cargo-fuzz
cargo fuzz run fuzz_parser
```

cargo fuzz es separado de cargo test y cargo bench.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="github-actions-es"></a>

### GitHub Actions

El proyecto incluye Rust CI en .github/workflows/rust.yml.

El workflow se ejecuta en push y pull_request hacia main.

Jobs CI:

| Job | Proposito |
|---|---|
| Format | Ejecuta cargo fmt --check. |
| Check | Ejecuta cargo check --all-targets. |
| Clippy | Ejecuta clippy con features default y seleccionadas, con warnings denegados. |
| Test | Ejecuta pruebas con features default y opcionales. |
| Examples | Ejecuta ejemplos basic_usage y hardening_usage. |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="cobertura-actual-de-pruebas-es"></a>

### Cobertura actual de pruebas

Fase 05 conserva la cobertura de pruebas unitarias, integracion, manipulacion y propiedades de Fase 04, y agrega ejecucion CI automatizada para:

- Errores de dominio.
- Modelo base.
- Extraccion de namespace.
- Validacion de namespace.
- Parseo de identificador de mensaje.
- Clasificacion de familia.
- Parseo de MessageType.
- Parser XML.
- Extraccion de campos comunes.
- Parseo decimal de CtrlSum.
- Validacion datetime RFC3339.
- Validacion NbOfTxs.
- Acumulacion de ValidationReport.
- Ayudantes comunes de validacion.
- Reglas pain.001.
- Reglas pain.002.
- Reglas pacs.008.
- Reglas pacs.002.
- Reglas pacs.004.
- Reglas camt.053.
- Reglas camt.054.
- Reglas camt.056.
- Enrutamiento validate_full.
- Fixtures validos.
- Fixtures invalidos.
- Ejemplo basic_usage.
- Ejemplo hardening_usage.
- Feature opcional CLI.
- Feature opcional observability.
- Feature opcional streaming.
- Feature opcional security.
- Feature opcional xml_normalization.
- Estabilidad SHA-256.
- Verificacion de digest en tiempo constante.
- API SecureBuffer.
- Normalizacion XML deterministica.
- Manipulacion por monto.
- Manipulacion por moneda.
- Manipulacion por MsgId.
- XML roto con error controlado.
- Entradas arbitrarias del parser sin panic.
- Entradas arbitrarias del validador sin panic.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="benchmarks-es"></a>

### Benchmarks

Los benchmarks Criterion estan disponibles con:

```powershell
cargo bench
cargo bench --features security
```

Cobertura actual de benchmarks:

- parse_document sobre muestra valida pain.001.
- validate_basic sobre muestra valida pain.001.
- validate_full sobre muestra valida pain.001.
- Hashing XML SHA-256 sobre muestra valida pain.001 cuando security esta habilitado.

Resumen local mas reciente de benchmarks Fase 04:

| Benchmark | Resultado aprox |
|---|---:|
| parse_document_valid_pain | 12.949 us |
| validate_basic_valid_pain | 13.675 us |
| validate_full_valid_pain | 24.460 us |
| security_xml_sha256_valid_pain | 4.2974 us |

Una explicacion en lenguaje sencillo de estos resultados esta disponible en docs/BENCHMARKS_PHASE_04.md.

Los reportes Criterion se generan localmente bajo target/criterion y no se versionan.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="feature-flags-es"></a>

### Feature flags

| Feature | Proposito | Estado |
|---|---|---|
| xml | Soporte XML para el parser core | Default |
| validation | Soporte de validacion estructural y reglas MVP | Default |
| cli | Interfaz local de linea de comandos opcional | Opcional |
| observability | Integracion opcional con tracing | Opcional |
| streaming | Dependencia opcional quick-xml para soporte streaming futuro | Opcional |
| security | SHA-256, fingerprint, SecureBuffer y verificacion subtle opcional | Opcional |
| xml_normalization | Normalizacion XML deterministica opcional, no C14N oficial | Opcional |

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="checklist-de-release-futuro-es"></a>

### Checklist de release futuro

No es requerido para cerrar Fase 05, pero queda preparado para un release futuro:

- README completo.
- CHANGELOG actualizado.
- Licencias presentes.
- Version SemVer revisada.
- CI en verde.
- cargo package validado.
- cargo publish --dry-run validado.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

<a id="licencia-es"></a>

### Licencia

Este proyecto esta licenciado bajo cualquiera de las siguientes licencias, a eleccion del usuario:

- MIT License
- Apache License 2.0

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

---

## Contacto

Responsable tecnico:

```text
Ing. Elmer Nelson Saucedo Lopez
AI Software Developer | Python Backend | RAG, NLP, PostgreSQL & Automation | Rust Backend Projects
Tipo de proyecto: Crate Rust de portafolio tecnico profesional
```

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>
