# Seguimiento único

## Fase 0 — preparación

| ID | Estado | Criterio y evidencia |
| --- | --- | --- |
| P0-01 | Verificado | Repositorio público independiente inicializado; rama setup/phase-0 creada. |
| P0-02 | Verificado | Workspace Rust, cuatro pruebas y fmt/clippy/build --locked aprobados en 339eb87; [CI #1](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887150322). |
| P0-03 | Verificado | Regla Protect main activa, sin bypass, PR y check rust obligatorios; constatada en captura del propietario del 2026-12-07. PR #1 integrado en main 0cc6f41 después de [CI #8](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47889810828). |
| P0-04 | Verificado (prueba técnica) | FFI OCCT 7.6.3, B-rep válida, volúmenes 24000 y 30000 mm³, cinco pruebas geométricas y cuatro de núcleo; [CI #4](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887878524), SHA 118c0dc. Licencias de redistribución aún pendientes. |
| P0-05a | Verificado | Triangulación OCCT de cajas: 12 triángulos, orientación exterior, límites, área, volumen y errores; 12/12 pruebas en [CI #14](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47891482235), PR #3 integrado en main 0589e13. |
| P0-05b | Verificado (prueba técnica virtual) | Ventana egui/wgpu, clic/arrastre/cierre, escalado 100/150 %, 640x480 y píxeles de malla y selección; [CI #21](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47898274786), dbd6be2. Integrado en main b0533f3 (PR #4). |
| P0-06 | Verificado | Actualizar checkout a v5.0.0, SHA 08c6903cd8c0fde910a37f88322edcfb5dd907a8, action.yml declara node24. [CI #24](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47899131388) exitosa; integrado en b0533f3. |

Licencias de código propio aprobadas el 2026-12-07; texto MPL-2.0 incluido en LICENSE; no se declara incompatibilidad con licencias secundarias (el Exhibit B del texto estándar no constituye una designación del proyecto).
CI verificada en Ubuntu 24.04 x86-64, Rust 1.85.1 y OCCT 7.6.3+dfsg1-7.1build1. Lockfile escrito inicialmente sin Cargo local y validado mediante --locked.
La prueba OCCT devuelve volumen y añade una malla temporal de caja (verificada en CI #14); no hay persistencia, geometría persistente, historial, SDK, plugins, CLI, MCP ni UI funcionales. IDs de documentos locales a una sesión.
La prueba gráfica virtual admite egui/wgpu como candidato para fase 1, no como decisión irreversible. No fijar la UI definitiva sin GPU física, accesibilidad, paneles y rendimiento. Mantener la revisión de licencias, seguridad y límites.

P0-05b: ventana experimental independiente en probes/viewport, eframe 0.31.1/wgpu, proyección ortográfica de caja OCCT y selección de triángulo. CI #17 verificó compilación y ventana virtual, Vulkan Mesa llvmpipe (CPU), clic, arrastre y cierre por Esc. Lockfile exacto recuperado de esa ejecución y añadido en esta rama. CI #19 --locked exitosa (12 pruebas y ventana); inventario Linux de 195 entradas revisado y guardado. CI #21 exitosa: escalado 100/150 %, redimensionado a 640x480 y píxeles capturados verificados. GPU física, selección CAD precisa, accesibilidad y avisos de redistribución pendientes. PR #4 fusionado tras CI #24 exitosa. No es visor definitivo.

Evidencia inicial: https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47895000557 (SHA 7d59f93), 12 pruebas del núcleo y geometría; prueba gráfica exitosa. No se ha inspeccionado una captura de pantalla ni probado hardware físico.

Fase 0 cerrada como prueba técnica virtual; hardware físico, accesibilidad, selección precisa y auditoría de distribución permanecen abiertos.

## Fase 1 — infraestructura mínima

| ID | Estado | Criterio |
| --- | --- | --- |
| P1-01 | En progreso | Registro y despachador común inicial: herramientas semánticas de documentos, identificadores estables, errores explícitos, validación y pruebas de aislamiento; sin UI ni protocolos duplicados. |
| P1-02 | Pendiente | Estado por documento y transacciones, deshacer/rehacer y persistencia versionada, con pruebas de fallo y reapertura. |
| P1-03 | Pendiente | Servicio geométrico con propiedad explícita y visor integrado, navegación y selección; pruebas reales. |
| P1-04 | Pendiente | CLI headless y MCP real conectados al mismo despachador; pruebas de paridad y errores. |

Subtareas orientativas; detallar y verificar de forma incremental conforme al prompt maestro. Fase 0 integrada mediante PR #4. La distribución y validación en hardware físico permanecen pendientes; no se anuncia soporte Windows/macOS.

P1-01a: catálogo interno y despachador Rust con dos herramientas reales de documento (create/get), permisos denegados por defecto, errores, contexto explícito e IDs de sesión. Cinco pruebas nuevas pendientes de CI. No es SDK serializado ni host de plugins; faltan permisos por documento, registro extensible, esquemas, revisiones, transacciones y adaptadores.
