# ADR 0001 — Prueba OCCT nativa

Estado: prueba técnica verificada en [CI #4](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47887878524), SHA 118c0dc31abe40415e881d3ca2278a0bcdde1fa1. OCCT 7.6.3+dfsg1-7.1build1; ambos volúmenes exactos en los logs, nueve pruebas aprobadas y compilación correcta. No es API definitiva.

Se elige el paquete OCCT 7.6.3 de Ubuntu 24.04 x86-64 para comprobar el enlace real, no como compromiso de versión final. El puente propio C++17 se compila como archivo estático y enlaza bibliotecas OCCT compartidas del sistema. El paquete de visualización cubre cabeceras transitivas de la distribución, no añade un visor. No se usa ABI Rust dinámica ni se devuelven punteros o tipos OCCT. Las excepciones C++ se convierten en errores; el acceso queda serializado mediante mutex Rust. No se afirma seguridad global de OCCT ni aislamiento de fallos nativos.

Criterios: B-rep sólida válida y volumen calculado por BRepGProp sin triangulación, caja 20×30×40 mm = 24000 mm³; segunda caja 25×30×40 = 30000 mm³; tolerancia absoluta de prueba 1e-6 mm³. Dimensiones finitas entre 0.001 y 10000 mm (límite experimental). Casos inválidos y llamadas concurrentes. No es regeneración paramétrica, persistencia o API pública: cada prueba crea un sólido temporal que se destruye en el puente.

Referencias: https://packages.ubuntu.com/source/noble/opencascade y https://sources.debian.org/src/opencascade/7.6.3%2Bdfsg1-7/src/BRepGProp/BRepGProp.hxx/ . Licencia y límites de distribución en docs/licenses.md.

Siguiente diseño tras validar: servicio de geometría con manejadores opacos y propietarios explícitos, integración con documentos y presupuesto de operaciones; revisar concurrencia, errores y plataforma. No congelar esta API experimental como SDK.
