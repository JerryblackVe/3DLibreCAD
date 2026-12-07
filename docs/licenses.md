# Inventario inicial de licencias

Decisión aprobada: aplicación y plugins oficiales MPL-2.0; SDK público MIT OR Apache-2.0.

| Componente | Licencia | Estado |
| --- | --- | --- |
| librecad3d-core | MPL-2.0 | Código propio; sin dependencias externas Rust |
| Futuro SDK | MIT OR Apache-2.0 | Aún no implementado |
| OpenCascade | LGPL-2.1 con excepción OCCT | Prueba con paquetes Ubuntu Noble 7.6.3; enlace dinámico; versión instalada se registra en CI. Avisos completos y obligaciones de distribución pendientes. |
| librecad3d-geometry | MPL-2.0 | Puente C++ propio mínimo y envoltorio Rust; usa OCCT |
| actions/checkout | MIT | Herramienta de CI, no distribuida con el producto; checkout v5.0.0 fijado por SHA; CI de actualización pendiente |

Textos oficiales: [MPL-2.0](https://mozilla.org/MPL/2.0/), [MIT](https://spdx.org/licenses/MIT.html), [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), [OCCT](https://github.com/Open-Cascade-SAS/OCCT/blob/master/dox/license.md).

El código propio lleva identificador SPDX MPL-2.0; el texto estándar completo está en [LICENSE](../LICENSE), obtenido de SPDX license-list-data, blob ee6256cdb62a765749a71aae3abea32884301cd1. El Exhibit B es parte del texto estándar, no un aviso adoptado por este proyecto. El SDK aún no existe. Antes de empaquetar, incluir los textos y avisos completos de las licencias aplicables y verificar las obligaciones de redistribución. No se distribuye OCCT en esta etapa. No se ha realizado una auditoría legal completa.

Este software utiliza Open CASCADE Technology, © OPEN CASCADE SAS. La excepción requiere aviso destacado y no elimina las obligaciones de LGPL 2.1 para ejecutables enlazados. En esta prueba se usan bibliotecas compartidas instaladas por el sistema; no se redistribuyen binarios de OCCT. Antes de distribuir, revisar avisos, textos, código fuente correspondiente y posibilidad de reemplazar las bibliotecas. Fuente de versión: https://packages.ubuntu.com/source/noble/opencascade ; licencia de la versión: https://sources.debian.org/src/opencascade/7.6.3%2Bdfsg1-7/debian/copyright/ . No es una auditoría definitiva.

| Componente experimental | Licencia | Estado |
| --- | --- | --- |
| eframe/egui 0.31.1 | MIT OR Apache-2.0 | Candidato UI, revisión transitiva pendiente |
| wgpu (transitivo) | MIT OR Apache-2.0 | Candidato gráfico; versión y árbol fijados en probes/viewport/Cargo.lock generado por Cargo en CI #17; nueva comprobación pendiente |

No distribuir la prueba gráfica hasta revisar el árbol completo de dependencias, licencias y avisos.

El lockfile gráfico contiene 320 entradas de paquete (incluye destinos distintos de Linux). CI obtiene el inventario de licencias declarado por los paquetes mediante `cargo metadata --locked --filter-platform x86_64-unknown-linux-gnu`. Pendientes: revisión efectiva del inventario, licencias con archivos especiales, avisos, dependencias nativas y vulnerabilidades; no se afirma cumplimiento integral ni se distribuyen binarios.

## Revisión preliminar del visor Linux

Fuente: [CI #19](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47896821711), SHA c551a11. [Inventario declarado](viewport-licenses-linux.tsv) de 195 entradas (193 externas y dos propias); todas tienen expresión de licencia, ninguna declara license_file. Se revisaron las expresiones agrupadas: MIT, Apache-2.0, BSD, Zlib, ISC, CC0, Unicode-3.0 y alternativas permisivas, además de MPL-2.0 propio. No se detectó una expresión de copyleft fuerte en ese inventario Rust, pero no se verificaron textos reales ni recursos incluidos. Ocho expresiones antiguas con / necesitan normalización y confirmación. epaint_default_fonts requiere MIT/Apache más OFL-1.1 y Ubuntu-font-1.0: conservar avisos, licencias y restricciones de nombres de fuente. Unicode-3.0 exige avisos correspondientes. Pendientes auditoría de vulnerabilidades, dependencias nativas, otras plataformas y obligaciones de redistribución OCCT. No se autoriza distribución de binarios por esta revisión.
