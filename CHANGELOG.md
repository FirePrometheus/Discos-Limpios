# Registro de cambios

Todos los cambios relevantes de este proyecto se documentan aquí.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

## [2.1.0] - 2026-12-08

### Agregado
- **Instalador para Windows** (`Discos-Limpios-Setup.exe`): sin permisos de administrador, en español, instala WebView2 si falta y descarga el acelerador de Everything (con verificación de firma). Aparece en *Aplicaciones instaladas* para desinstalar.
- Instalación en una línea con PowerShell (`instalar.ps1`).
- Botón de descarga en la portada del repositorio, que siempre apunta a la última versión.
- `SHA256SUMS.txt` en cada versión, para verificar las descargas.

### Cambiado
- El ejecutable ahora se llama `Discos-Limpios.exe`.
- La versión portable se publica como `Discos-Limpios-portable-windows-x64.zip`.

## [2.0.0] - 2026-12-08

Primera versión pública.

### Agregado
- App nativa para Windows con Tauri 2 y Rust (~10 MB, sin instalación).
- Mapa de uso por unidad y carpeta con mapa de bloques navegable.
- Motor de indexación con dos niveles: índice de Everything (vía `Everything64.dll`) y recorrido paralelo propio.
- Búsqueda de duplicados con hash parcial y completo BLAKE3, caché persistente de hashes y lectura secuencial en discos mecánicos.
- Compatibilidad con OneDrive: los archivos solo en la nube nunca se descargan.
- Limpieza de cachés por antigüedad (temporales, npm, pip, cargo, NVIDIA, DirectX, volcados de errores).
- Reglas de protección por carpeta, palabra y extensión. Las carpetas del sistema están siempre protegidas.
- Envío a la Papelera de reciclaje, con aviso de Windows si algo no cabe.
- Interfaz con estética "cyberpunk industrial biofílico" y fuentes incluidas.
- Compilación automática en GitHub Actions y publicación de versiones.

## [1.0.0] - 2026-12-07

Prototipo interno en Python con interfaz web local (no publicado).

[Sin publicar]: https://github.com/FirePrometheus/Discos-Limpios/compare/v2.1.0...HEAD
[2.1.0]: https://github.com/FirePrometheus/Discos-Limpios/compare/v2.0.0...v2.1.0
[2.0.0]: https://github.com/FirePrometheus/Discos-Limpios/releases/tag/v2.0.0
