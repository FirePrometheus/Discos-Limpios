# Cómo contribuir a Discos+Limpios

¡Gracias por tu interés! Este documento explica cómo proponer cambios.

## Antes de empezar

- Revisa los [issues abiertos](https://github.com/FirePrometheus/Discos-Limpios/issues) para no duplicar trabajo.
- Para cambios grandes, abre primero un issue y conversemos el enfoque.
- Al participar aceptas el [Código de conducta](CODE_OF_CONDUCT.md).

## Principios del proyecto

Toda contribución debe respetar estos principios, que son la razón de ser de la app:

1. **Nunca borrar de forma definitiva.** Toda eliminación pasa por la Papelera de reciclaje (`win::send_to_recycle_bin`).
2. **Lo protegido no se toca.** Toda acción que elimine algo debe pasar por `Protector::reason` en el backend, no solo en la interfaz.
3. **No descargar archivos de la nube.** Los archivos de OneDrive "solo en la nube" no se abren ni se leen.
4. **Rápida y liviana.** Evita dependencias pesadas; mide antes de optimizar.

## Entorno de desarrollo

Requisitos: Rust estable (MSVC), Node.js 20+ y Visual Studio Build Tools con *Desarrollo para escritorio con C++*.

```powershell
npm ci
npx tauri dev          # app con recarga en caliente de la interfaz
npx tauri build --no-bundle
```

Antes de enviar un cambio:

```powershell
cd src-tauri
cargo fmt
cargo clippy --release
```

## Flujo de trabajo

1. Haz un *fork* y crea una rama descriptiva: `feat/exportar-csv`, `fix/onedrive-rutas`.
2. Commits pequeños y con mensajes claros, idealmente en formato [Conventional Commits](https://www.conventionalcommits.org/es/) (`feat:`, `fix:`, `docs:`…).
3. Actualiza `CHANGELOG.md` en la sección *Sin publicar*.
4. Abre un *pull request* completando la plantilla. La compilación en GitHub Actions debe pasar.

## Estilo

- **Rust**: `cargo fmt` y sin advertencias nuevas de `clippy`. Los comentarios y los mensajes de la interfaz van en español.
- **Interfaz** (`ui/`): HTML, CSS y JavaScript sin frameworks ni dependencias externas. Mantén la paleta definida en las variables CSS de `:root`.
- Explica en el PR cómo probaste el cambio (unidades, cantidad de archivos, tiempos).

## Reportar errores

Usa la plantilla de *bug report* e incluye la versión de Windows, la versión de la app, si Everything estaba abierto y los pasos para reproducir el problema. **No incluyas rutas ni nombres de archivos privados** en capturas o registros.
