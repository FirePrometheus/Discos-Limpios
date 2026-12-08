# Arquitectura

Discos+Limpios es una app [Tauri 2](https://tauri.app/). Tiene un **motor en Rust** (`src-tauri/src`) y una **interfaz web estática** (`ui/`) que se muestra con WebView2, que viene incluido en Windows. Ambas partes se comunican con `window.__TAURI__.core.invoke(...)`.

```
┌────────────────────────── ui/index.html ──────────────────────────┐
│  Unidades y mapa │ Duplicados │ Cachés │ Reglas   (HTML/CSS/JS)    │
└──────────────┬─────────────────────────────────────────────────────┘
               │ invoke("start_scan" | "tree" | "start_dupes" | …)
┌──────────────▼──────────── main.rs (comandos) ─────────────────────┐
│  AppState: config · reglas (Protector) · trabajos · caché hashes   │
├──────────┬──────────┬───────────┬───────────┬──────────┬──────────┤
│ scan.rs  │ dupes.rs │ caches.rs │ protect.rs│ jobs.rs  │ win.rs   │
│ mapa     │ duplic.  │ cachés    │ reglas    │ hilos +  │ API de   │
│          │ + hash   │           │           │ progreso │ Windows  │
├──────────┴────┬─────┴───────────┴───────────┴──────────┴──────────┤
│ everything.rs │ hashcache.rs                                       │
│ (Everything64.dll, opcional) │ (hashes.json persistente)           │
└───────────────┴────────────────────────────────────────────────────┘
```

## Módulos

| Archivo | Responsabilidad |
|---|---|
| `main.rs` | Estado de la app y comandos que expone a la interfaz. Los comandos pesados corren en hilos para no bloquear la ventana. |
| `jobs.rs` | Trabajos en segundo plano con progreso consultable (`job_status`) y cancelación. |
| `scan.rs` | Construye el árbol de carpetas con tamaños (total, local y en la nube) y los archivos más grandes por carpeta. |
| `everything.rs` | Carga dinámica de `Everything64.dll` y consulta del índice de Everything. |
| `dupes.rs` | Duplicados: lista por tamaño, hash parcial y completo (BLAKE3), emparejamiento por nombre de los archivos solo en la nube. |
| `hashcache.rs` | Caché persistente `ruta → (tamaño, fecha, hash parcial, hash completo)`. |
| `caches.rs` | Definición de las cachés conocidas, su cálculo por antigüedad y su limpieza. |
| `protect.rs` | Reglas de protección: carpetas (con comodines y variables de entorno), palabras completas y extensiones. Incluye las carpetas del sistema. |
| `win.rs` | Llamadas directas a Win32: unidades, atributos de archivo, Papelera (`SHFileOperationW`), tamaño de papeleras y detección de HDD (`IOCTL_STORAGE_QUERY_PROPERTY`). |
| `config.rs` | Configuración en `%APPDATA%\io.github.fireprometheus.discoslimpios\config.json`. |

## Motores de indexación

1. **Everything** (si está activado en *Reglas*, Everything está abierto y existe `Everything64.dll` junto al ejecutable). Se busca `"<carpeta>\"` con coincidencia de ruta y se piden la ruta completa, el tamaño y la fecha. El árbol se arma en memoria a partir de los resultados.
2. **Recorrido paralelo**. Usa `std::fs::read_dir` (que en Windows aprovecha `FindFirstFileEx`) con Rayon: cada subcarpeta es una tarea. Se omiten enlaces simbólicos y *junctions* para evitar ciclos.

Si Everything no responde, o no tiene la carpeta en su índice, se usa automáticamente el recorrido paralelo.

## Duplicados

1. Lista de archivos de al menos *N* MB en las carpetas elegidas (con Everything o con el recorrido), sin repetir rutas.
2. Agrupación por tamaño exacto. Solo los grupos con dos o más archivos son candidatos.
3. Separación por disco: los grupos que tocan un **HDD** se procesan de a uno, ordenados por ruta. Los que están solo en **SSD** se procesan con 8 hilos. Ambos frentes avanzan a la vez.
4. Por cada candidato local: hash **parcial** (primeros y últimos 64 KB). Si coincide con otro, hash **completo** con BLAKE3. Ambos pasan antes por la caché de hashes.
5. Los archivos **solo en la nube** (atributos `RECALL_ON_DATA_ACCESS`, `RECALL_ON_OPEN` u `OFFLINE`) nunca se abren: se agregan al grupo cuyo nombre coincide y el grupo queda como *probable*.
6. Para cada grupo se calcula el espacio recuperable en disco local.

## Seguridad al eliminar

- La interfaz deshabilita las acciones sobre elementos protegidos, y **el motor vuelve a comprobarlo** en `trash`: si cualquier ruta está protegida, no se envía nada.
- `SHFileOperationW` con `FOF_ALLOWUNDO | FOF_WANTNUKEWARNING`: todo va a la Papelera, y Windows pregunta antes de borrar de forma definitiva algo que no cabe.
- La interfaz impide marcar todas las copias de un grupo de duplicados.
- La app nunca vacía papeleras.

## Interfaz

`ui/index.html` es un único archivo sin dependencias. Las fuentes están en `ui/fonts`, así que la app funciona sin conexión. La paleta está en las variables CSS de `:root`:

- **Rojo volcánico** (`--magma`, `--magma-hot`, `--ember`): color principal y acciones.
- **Negro volcánico** (`--obsidian`, `--basalt`, `--ash`, `--slag`): fondos y estructura.
- **Verde selva valdiviana** (`--selva`, `--helecho`, `--musgo`): elementos protegidos, estados sanos y espacio recuperable.

## Instalador

El instalador lo genera Tauri con NSIS (`bundle.windows.nsis` en `tauri.conf.json`):

- `installMode: currentUser`: se instala en `%LOCALAPPDATA%\Discos+Limpios`, sin UAC.
- `webviewInstallMode: downloadBootstrapper`: si falta WebView2, lo descarga e instala en silencio.
- `src-tauri/windows/hooks.nsh`: después de instalar, ejecuta `obtener-everything-sdk.ps1` para traer `Everything64.dll`, que es opcional. Al desinstalar, la elimina.
- Las imágenes del asistente están en `src-tauri/windows/*.bmp`.

En GitHub Actions, cada etiqueta `v*` publica `Discos-Limpios-Setup.exe` con un nombre fijo, de modo que el enlace `releases/latest/download/Discos-Limpios-Setup.exe` siempre apunta a la última versión. También publica el `.zip` portable y `SHA256SUMS.txt`.
