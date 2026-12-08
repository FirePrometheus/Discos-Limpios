# Avisos de terceros

Discos+Limpios se distribuye bajo licencia MIT. Incluye o usa los siguientes componentes de terceros:

| Componente | Uso | Licencia |
|---|---|---|
| [Tauri](https://tauri.app/) | Marco de la aplicación | MIT / Apache-2.0 |
| [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) | Hash de archivos | CC0-1.0 / Apache-2.0 |
| [Rayon](https://github.com/rayon-rs/rayon) | Paralelismo | MIT / Apache-2.0 |
| [regex](https://github.com/rust-lang/regex), [serde](https://serde.rs/), [libloading](https://github.com/nagisa/rust_libloading) | Utilidades | MIT / Apache-2.0 (libloading: ISC) |
| [NSIS](https://nsis.sourceforge.io/) | Instalador de Windows (lo genera Tauri) | zlib/libpng |
| [Chakra Petch](https://fonts.google.com/specimen/Chakra+Petch) | Fuente de la interfaz (incluida en `ui/fonts`) | SIL Open Font License 1.1 |
| [JetBrains Mono](https://www.jetbrains.com/lp/mono/) | Fuente monoespaciada (incluida en `ui/fonts`) | SIL Open Font License 1.1 |

Los textos completos de las licencias de las fuentes están en `ui/fonts/`. Las dependencias de Rust y sus licencias se pueden listar con `cargo tree` o [`cargo about`](https://github.com/EmbarkStudios/cargo-about).

## Everything SDK (no incluido)

`Everything64.dll` es parte del [SDK de Everything](https://www.voidtools.com/support/everything/sdk/) de voidtools. **No se incluye en este repositorio ni en las versiones publicadas.** El script `scripts/obtener-everything-sdk.ps1` lo descarga desde el sitio oficial de voidtools y verifica su firma digital. Everything y su SDK pertenecen a voidtools.
