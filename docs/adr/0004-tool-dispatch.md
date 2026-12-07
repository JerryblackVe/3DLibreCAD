# ADR 0004 — Primer registro y despachador de herramientas

Estado: experimental, pendiente de CI. P1-01a. Dos servicios imprescindibles del núcleo, sin operaciones CAD de producto. Una tabla privada une descriptor y función; catalog() y Dispatcher::call consultan esa misma tabla. Los adaptadores futuros deben usarla, no llamar directamente a Documents. El módulo no depende de UI, red ni crates externos. La prueba gráfica anterior sigue siendo un ensayo aislado, no un adaptador funcional de este registro.

| ID | Versión | Entrada | Salida | Permiso |
| --- | --- | --- | --- | --- |
| core.documents.create | 1 | nombre UTF-8, no vacío tras trim, hasta 256 bytes | ID de sesión | CreateDocument |
| core.documents.get | 1 | ID explícito de sesión u64 | ID y nombre | ReadDocuments |

Ejemplos semánticos: crear A devuelve ID de sesión 1 en una sesión nueva; consultar 1 devuelve A. No son comandos CLI ni llamadas MCP disponibles. Errores: unknown_tool, permission_denied, invalid_input, document_not_found, empty_name, name_too_long, id_exhausted. Crear modifica solo el registro en memoria; get no modifica estado. Sin archivos, red, geometría ni efectos externos. Sin undo, previa o cancelación todavía; no declarar estos soportes. Los IDs no sobreviven a reiniciar la sesión.

Grants es un valor de confianza entregado por el futuro host, no parte de los argumentos del usuario. Denegación por defecto y comprobación antes de invocar handler. No constituye aislamiento de plugins ni autorización por documento. Dispatcher posee los documentos y requiere &mut self para ejecutar; no afirma seguridad de concurrencia entre procesos. Próximos cortes: limitar recursos, contrato serializable y esquemas, contexto/revisiones y permisos por documento, transacciones, registro dinámico seguro y exposición SDK/CLI/MCP. No congelar estos tipos como API estable. Evitar que interfaces de producto eludan el despachador.

Criterios de este corte: catálogo sin IDs duplicados y ejecución de entradas declaradas, coincidencia de salida, dos documentos independientes, permisos separados, denegación por defecto, entradas inválidas y errores sin asignación accidental de IDs. Cinco pruebas nuevas; fmt/clippy/test/build --locked pendientes.
