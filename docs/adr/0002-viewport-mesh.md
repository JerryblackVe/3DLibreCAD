# ADR 0002 — Prueba de triangulación para el visor

Estado: prueba verificada en [CI #14](https://github.com/JerryblackVe/3DLibreCAD/actions/runs/47891482235), SHA 74b6119, 12 pruebas aprobadas; integrada en main 0589e13. Áreas 5200/5900 mm², volúmenes 24000/30000 mm³. Se añade BRepMesh_IncrementalMesh al puente OCCT, con deflexión lineal absoluta 0.01 mm, angular 0.5 rad, sin paralelismo interno. Se aplica TopLoc_Location y se invierte la orientación de caras REVERSED. El límite de 12 triángulos corresponde exclusivamente a esta prueba de cajas; no es contrato general de geometría.

Se valida el sólido antes de triangular. El puente comprueba punteros, capacidad, índices, finitud y cantidad de triángulos; devuelve errores sin exponer memoria nativa. Rust serializa las llamadas con el mismo mutex de la prueba de volumen. Un resultado parcial se descarta si la llamada falla.

Las pruebas comprueban orientación exterior, caja envolvente, área analítica y volumen firmado de la malla frente al volumen exacto OCCT en dos cajas. Tolerancias de prueba: 1e-9 mm en límites, 1e-6 mm² en área y 1e-6 mm³ en volumen. No se generalizan a superficies curvas. No se guardan sólidos, identificadores de cara, normales interpoladas ni conectividad persistente. Falta evaluar la GPU, el picking y el diseño del contrato general de mallas.

Se conserva la elección experimental OCCT 7.6.3 y el alcance Linux x86-64; TKMesh es parte de OCCT ya inventariado. No se añaden dependencias Rust.
