# Seguimiento único

## Fase 0 — preparación

| ID | Estado | Criterio |
| --- | --- | --- |
| P0-01 | Verificado | Repositorio público independiente inicializado; rama setup/phase-0 creada. |
| P0-02 | Verificado | Workspace mínimo en Rust, registro de documentos en memoria y CI: fmt, clippy, cuatro pruebas y build --locked exitosos en el SHA 339eb87; [CI #1](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887150322). PR #1 aún abierto. |
| P0-03 | Bloqueado | Protección de main requiere acción del propietario; no fusionar hasta comprobarla. |
| P0-04 | En progreso | Prueba FFI real Rust/OCCT, geometría B-rep válida y volumen medido; revisar licencias de versión seleccionada. |
| P0-05 | Pendiente | Prueba técnica UI/visor, selección, DPI y entorno gráfico real; evaluar egui/wgpu. |

Licencias de código propio aprobadas el 2026-12-07; análisis de dependencias continúa.
Terminal local: Debian 13, Git 2.47.3, CMake 3.31.6, C++ 14.2; sin Rust/Cargo/OCCT detectados. X11 no accesible; DNS de GitHub y rust-lang sin resultado. CI #1 verificada (4/4 pruebas); CI de OCCT pendiente.
El lockfile inicial se escribió manualmente porque no hay Cargo local: validado con Cargo --locked en CI #1; nueva entrada de geometría pendiente de CI.
Hay una prueba experimental de volumen OCCT, pendiente de CI; no hay todavía persistencia, geometría persistente, historial, SDK, plugins, CLI, MCP ni UI funcionales. Los IDs actuales son locales a una sesión.
