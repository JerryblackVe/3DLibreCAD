# ADR 0003 — Ventana experimental egui/wgpu

Estado: prueba en preparación, no decisión final. Se aísla en probes/viewport con workspace propio para no alterar el lockfile del núcleo. eframe 0.31.1, sin features por defecto, wgpu + X11 + fuentes. Candidata compatible con Rust 1.85; resolver dependencias transitivas con Cargo y guardar lockfile antes de integrar. Referencias: https://docs.rs/crate/eframe/0.31.1/features y https://docs.rs/crate/eframe/0.31.1.

Se usa la malla real de la caja OCCT, no un dibujo fijo. Proyección ortográfica CPU, descarte de caras posteriores y ordenación aproximada de profundidad para una caja convexa; egui/wgpu pinta los polígonos. Ratón gira y selecciona un triángulo visible; no equivale a picking B-rep persistente ni z-buffer 3D. Cierre por Esc. No hay documentos, edición CAD, aceleración física verificada ni contrato SDK de visor.

CI experimental: Ubuntu/Xvfb, Vulkan Mesa por software, xdotool para clic y arrastre reales en ventana virtual. Se exige salida de adaptador y eventos de interacción. No sustituye pruebas en GPU física, DPI, accesibilidad, ventanas pequeñas ni evaluación de rendimiento. La resolución inicial de dependencias imprime el lockfile para guardarlo en un commit posterior; no fusionar hasta tener lockfile revisado y CI --locked reproducible. Revisar licencias transitivas antes de distribuir.
