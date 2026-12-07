# Seguimiento único

## Fase 0 — preparación

| ID | Estado | Criterio |
| --- | --- | --- |
| P0-01 | Verificado | Repositorio público independiente inicializado; rama setup/phase-0 creada. |
| P0-02 | En progreso | Workspace mínimo en Rust, registro de documentos en memoria y CI: fmt, clippy, cuatro pruebas y build --locked exitosos en el mismo SHA. |
| P0-03 | Pendiente | Protección de main y revisión de PR; no fusionar hasta comprobarla. |
| P0-04 | Pendiente | Prueba FFI real Rust/OCCT, geometría B-rep válida y volumen medido; revisar licencias de versión seleccionada. |
| P0-05 | Pendiente | Prueba técnica UI/visor, selección, DPI y entorno gráfico real; evaluar egui/wgpu. |

Licencias de código propio aprobadas el 2026-12-07; análisis de dependencias continúa.
Terminal local: Debian 13, Git 2.47.3, CMake 3.31.6, C++ 14.2; sin Rust/Cargo/OCCT detectados. X11 no accesible; DNS de GitHub y rust-lang sin resultado. CI remota pendiente de evidencia.
El lockfile inicial se escribió manualmente porque no hay Cargo local: verificarlo con Cargo --locked, no considerarlo generado localmente.
No hay todavía persistencia, geometría, historial, SDK, plugins, CLI, MCP ni UI funcionales. Los IDs actuales son locales a una sesión.
