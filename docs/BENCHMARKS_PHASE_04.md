# Benchmarks Phase 04 - iso20022-payment-core

## 1. Que es un benchmark

Un benchmark es una medicion de velocidad.

No es una prueba para saber si el codigo funciona. Para eso existen los tests.

Un benchmark responde una pregunta diferente:

~~~text
Cuanto tarda el proyecto en hacer una tarea concreta?
~~~

En este proyecto, los benchmarks miden cuanto tarda el crate en leer, revisar y calcular hash sobre un XML ISO 20022 de ejemplo.

## 2. Por que se hacen benchmarks

Se hacen para tener una referencia clara del rendimiento del nucleo.

Esto ayuda a responder preguntas simples:

- El parser es rapido?
- La validacion basica agrega mucho costo?
- La validacion completa sigue siendo ligera?
- Calcular SHA-256 sobre un XML es costoso o barato?
- El proyecto puede medir su propio rendimiento de forma repetible?

Los benchmarks tambien ayudan a comparar cambios futuros. Si una fase posterior vuelve mas lento el parser o el validador, Criterion puede mostrar esa diferencia.

## 3. Que se midio en Fase 04

En Fase 04 se midieron cuatro tareas:

| Benchmark | Que mide |
|---|---|
| parse_document_valid_pain | Tiempo para leer e inspeccionar un XML pain.001 valido. |
| validate_basic_valid_pain | Tiempo para hacer validacion estructural basica. |
| validate_full_valid_pain | Tiempo para hacer validacion completa MVP. |
| security_xml_sha256_valid_pain | Tiempo para calcular SHA-256 sobre un XML valido. |

## 4. Que significa pain.001 en estas pruebas

pain.001 es un tipo de mensaje ISO 20022 usado para iniciar transferencias de credito.

En este benchmark se usa un XML pequeno y valido de ejemplo. No representa una carga bancaria productiva real. Sirve como muestra controlada para medir el comportamiento del crate.

## 5. Resultados locales de Fase 04

Resultados tomados de la ejecucion local de Fase 04 en Windows:

| Benchmark | Resultado aproximado |
|---|---:|
| parse_document_valid_pain | 12.949 us |
| validate_basic_valid_pain | 13.675 us |
| validate_full_valid_pain | 24.460 us |
| security_xml_sha256_valid_pain | 4.2974 us |

La unidad `us` representa microsegundos.

Un microsegundo es una millonesima parte de un segundo. Por eso estos resultados indican tiempos muy pequenos.

## 6. Lectura sencilla de los resultados

### parse_document_valid_pain

Resultado aproximado:

~~~text
12.949 us
~~~

Esto significa que el crate puede leer e inspeccionar el XML de ejemplo en alrededor de 13 microsegundos.

En palabras simples: el parser es muy ligero para este caso de prueba.

### validate_basic_valid_pain

Resultado aproximado:

~~~text
13.675 us
~~~

Esto mide la validacion estructural basica.

La validacion basica revisa cosas como:

- XML bien formado.
- Namespace ISO 20022.
- Tipo de mensaje.
- Campos comunes principales.

El resultado es cercano al parseo, lo que indica que esta validacion agrega poco costo sobre leer el XML.

### validate_full_valid_pain

Resultado aproximado:

~~~text
24.460 us
~~~

Esto mide la validacion completa MVP.

La validacion completa hace mas trabajo que la validacion basica porque aplica reglas propias del mensaje pain.001, como conteos, sumas, moneda y campos requeridos.

Por eso tarda mas que validate_basic, pero sigue siendo un tiempo bajo para un XML pequeno.

### security_xml_sha256_valid_pain

Resultado aproximado:

~~~text
4.2974 us
~~~

Esto mide cuanto tarda calcular SHA-256 sobre el XML.

SHA-256 produce una huella digital del contenido. Si el XML cambia, el hash tambien cambia.

El resultado muestra que calcular el hash del XML de ejemplo es rapido y tiene bajo costo local.

## 7. Que prueban estos benchmarks

Estos benchmarks prueban rendimiento, no validez funcional.

La validez funcional se prueba con:

~~~powershell
cargo test
cargo test --features security
cargo test --features xml_normalization
~~~

Los benchmarks prueban velocidad con:

~~~powershell
cargo bench
cargo bench --features security
~~~

## 8. Donde quedan los reportes completos

Criterion genera reportes locales dentro de:

~~~text
target/criterion/
~~~

Esa carpeta no se versiona en Git porque es salida generada localmente.

Tambien puede borrarse con:

~~~powershell
cargo clean
~~~

Por eso este documento resume los resultados importantes de Fase 04 y deja una constancia versionada dentro de docs/.

## 9. Limitaciones de estos resultados

Estos numeros pueden cambiar segun:

- CPU.
- Memoria.
- Sistema operativo.
- Antivirus.
- Procesos abiertos.
- Temperatura del equipo.
- Carga del sistema.
- Versiones de dependencias.

Por eso deben leerse como una referencia local de Fase 04, no como una garantia universal de rendimiento productivo.

## 10. Conclusion sencilla

Los resultados indican que, para un XML ISO 20022 pequeno de ejemplo:

- Parsear el XML es rapido.
- Validar estructura basica es rapido.
- Validar reglas MVP agrega mas trabajo, pero sigue siendo ligero.
- Calcular SHA-256 es muy rapido.
- El proyecto ya tiene una forma reproducible de medir rendimiento.

Esto fortalece el valor tecnico del crate sin convertirlo en un motor bancario productivo, XMLDSig, PKCS12, XSD runtime ni C14N oficial.
