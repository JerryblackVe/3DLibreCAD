# Seguimiento único

## Fase 0 — preparación

| ID | Estado | Criterio y evidencia |
| --- | --- | --- |
| P0-01 | Verificado | Repositorio público independiente inicializado; rama setup/phase-0 creada. |
| P0-02 | Verificado | Workspace Rust, cuatro pruebas y fmt/clippy/build --locked aprobados en 339eb87; [CI #1](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887150322). |
| P0-03 | Verificado | Regla Protect main activa, sin bypass, PR y check rust obligatorios; constatada en captura del propietario del 2026-12-07. PR #1 integrado en main 0cc6f41 después de [CI #8](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47889810828). |
| P0-04 | Verificado (prueba técnica) | FFI OCCT 7.6.3, B-rep válida, volúmenes 24000 y 30000 mm³, cinco pruebas geométricas y cuatro de núcleo; [CI #4](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887878524), SHA 118c0dc. Licencias de redistribución aún pendientes. |
| P0-05a | En progreso | Triangulación OCCT de cajas: 12 triángulos, orientación exterior, límites, área, volumen y errores; CI pendiente. |
| P0-05b | Pendiente | Prueba técnica UI/visor, selección, DPI y entorno gráfico real; evaluar egui/wgpu. |
| P0-06 | Pendiente | Actualizar checkout fijado por SHA para eliminar advertencia de Node 20 y verificar CI. |

Licencias de código propio aprobadas el 2026-12-07; texto MPL-2.0 incluido en LICENSE; no se declara incompatibilidad con licencias secundarias (el Exhibit B del texto estándar no constituye una designación del proyecto).
CI verificada en Ubuntu 24.04 x86-64, Rust 1.85.1 y OCCT 7.6.3+dfsg1-7.1build1. Lockfile escrito inicialmente sin Cargo local y validado mediante --locked.
La prueba OCCT devuelve volumen y añade una malla temporal de caja (pendiente de CI); no hay persistencia, geometría persistente, historial, SDK, plugins, CLI, MCP ni UI funcionales. IDs de documentos locales a una sesión.
Próxima tarea tras validar la malla: visor real y selección. No fijar una UI sin pruebas. Mantener la revisión de licencias, seguridad y límites.
