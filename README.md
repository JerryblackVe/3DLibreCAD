# 3DLibreCAD

CAD 3D paramétrico independiente, gratuito, de código abierto y local, desarrollado en Rust con OpenCascade.

Estado: fase 1, infraestructura inicial. Fase 0 integrada en main mediante PR #4. No hay todavía una aplicación CAD funcional. El núcleo inicial permite crear y consultar documentos independientes en memoria.

## Compilación inicial
En Ubuntu 24.04 x86-64 instalar las bibliotecas de desarrollo OCCT del sistema:

```sh
sudo apt-get install libocct-foundation-dev libocct-modeling-data-dev libocct-modeling-algorithms-dev libocct-visualization-dev
```

Requiere Rust 1.85.1 (fijado en `rust-toolchain.toml`). Desde la raíz:
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

Linux x86-64 es el primer entorno verificado por CI. El núcleo y la prueba OCCT pasaron 12 pruebas en [CI #21](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47898274786). La ventana experimental se probó en Linux virtual; otras plataformas, plugins, SDK, MCP y CLI aún no están verificados.

## Licencias
Código propio de aplicación y plugins oficiales: [MPL-2.0](LICENSE).
Futuro SDK público: MIT OR Apache-2.0.
Ver [inventario](docs/licenses.md) y [seguimiento](TASKS.md).

## Prueba geométrica experimental

`librecad3d-geometry` construye una caja B-rep con Open CASCADE Technology, comprueba su validez y calcula volumen mediante OCCT. No conserva sólidos ni expone una herramienta de producto. La ejecución se verifica en CI. Ver [ADR 0001](docs/adr/0001-occt-probe.md).

Prueba de triangulación experimental en `box_triangles_mm`: doce triángulos de una caja OCCT, coordenadas en mm y orientación exterior. Verificada en [CI #14](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47891482235), 12/12 pruebas; no es un formato persistente. La B-rep se crea y valida antes de triangular; no se reconstruye a partir de la malla.

## Ventana experimental

`probes/viewport` evalúa egui/eframe 0.31.1 con wgpu, proyectando la malla OCCT de una caja convexa. Arrastrar para girar, clic para elegir triángulo y Esc para salir. El ensayo abrió una ventana virtual con Vulkan por software y superó clic, arrastre y cierre en [CI #17](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47895000557). No es un visor CAD completo. El lockfile generado se conserva; CI --locked exitosa en [CI #19](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47896821711). Inventario preliminar Linux revisado; CI #21 verificó escalado 100/150 %, redimensionado a 640x480 y píxeles de malla y selección. No hay validación en GPU física ni auditoría completa para redistribución. Ver `docs/adr/0003-viewport-window.md`.

## Registro central experimental

El módulo `librecad3d_core::tools` contiene un catálogo tipado y un despachador único con dos operaciones reales (`core.documents.create`, `core.documents.get`). Pruebas de permisos y aislamiento pendientes de CI; todavía no es SDK público ni contrato JSON/MCP/CLI. Ver [ADR 0004](docs/adr/0004-tool-dispatch.md).
