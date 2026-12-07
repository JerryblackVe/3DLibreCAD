# 3DLibreCAD — instrucciones permanentes

- Trabajar únicamente en este repositorio independiente. Nunca modificar OmniCAD.
- Leer TASKS.md y verificar rama y SHA antes de modificar código. Una tarea verificable a la vez; trabajar en rama, abrir PR, no hacer force-push ni fusionar sin revisión y CI.
- Rust para código propio; C/C++ solo para el puente imprescindible a OpenCascade. El núcleo no depende de UI. B-rep exacta OCCT; no sustituirla por mallas.
- Un registro y despachador funcional compartido por SDK, plugins, UI, MCP y CLI; sin algoritmos duplicados. Plugins externos aislados, permisos denegados por defecto. No usar ABI Rust dinámica como contrato.
- Documentos independientes, transacciones atómicas, IDs persistentes cuando se implemente persistencia, undo/redo y unidades explícitas mm/grados en contratos públicos.
- UI en español, internacionalizable; identificadores públicos en inglés. Local primero, sin cuenta obligatoria.
- Licencias aprobadas: MPL-2.0 para aplicación/plugins oficiales; MIT OR Apache-2.0 para SDK. Ver inventario.
- Ejecutar fmt, clippy, test y build bloqueado; no inventar pruebas ni resultados. Registrar riesgos y evidencia real. No publicar secretos, gastar dinero ni cambiar permisos sin autorización.
- Fases: 0 entorno/CI/pruebas UI-FFI; 1 infraestructura; 2 SDK/plugin externo y paridad real UI/CLI/MCP; 3 bocetos y extrusión paramétrica; 4 modelado; 5 intercambio y apariencia; 6 producto base.
- El prompt maestro del proyecto, versión 1.0, sigue vigente con el nombre actualizado a 3DLibreCAD. Este resumen no sustituye la especificación completa.
