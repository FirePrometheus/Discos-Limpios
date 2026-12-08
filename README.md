<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="Logo de Discos+Limpios">
</p>

<h1 align="center">Discos+Limpios</h1>

<p align="center">
  <b>Mapa de discos, duplicados y limpieza de cachés para Windows 11, sin tocar lo que importa.</b><br>
  App nativa, liviana (~10 MB) y rápida: usa el índice de <a href="https://www.voidtools.com/">Everything</a> cuando está disponible.
</p>

<p align="center">
  <a href="https://github.com/FirePrometheus/Discos-Limpios/actions/workflows/build.yml"><img src="https://github.com/FirePrometheus/Discos-Limpios/actions/workflows/build.yml/badge.svg" alt="Compilación"></a>
  <a href="https://github.com/FirePrometheus/Discos-Limpios/releases/latest"><img src="https://img.shields.io/github/v/release/FirePrometheus/Discos-Limpios?label=versi%C3%B3n" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/FirePrometheus/Discos-Limpios?label=licencia" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0b0909" alt="Windows 10 y 11">
</p>

<p align="center"><a href="#english">English summary below</a></p>

![Mapa de uso de una unidad](docs/captura-mapa.png)

## Qué hace

- **Mapa de uso por unidad y carpeta.** Un mapa de bloques navegable muestra qué ocupa espacio, junto con las subcarpetas y los archivos más grandes de cada nivel.
- **Duplicados verificados.** Solo lee los archivos que tienen otro del mismo tamaño. Primero compara un trozo (inicio y final) y luego el archivo completo con BLAKE3.
- **Respeto por OneDrive.** Los archivos que están solo en la nube se cuentan aparte y **nunca se descargan**. En los duplicados se comparan por nombre y tamaño, y se marcan como "probables".
- **Limpieza de cachés por antigüedad.** Temporales, npm, pip, cargo, shaders de NVIDIA y DirectX, y volcados de errores. Tú eliges la antigüedad mínima de cada uno.
- **Reglas de protección.** Carpetas, palabras y extensiones que nunca se pueden borrar desde la app (por defecto: música, imágenes, proyectos de audio y de arte).
- **Todo va a la Papelera.** Nada se borra de forma definitiva. Si algo no cabe en la Papelera, Windows avisa antes. La app nunca vacía papeleras.

![Búsqueda de duplicados](docs/captura-duplicados.png)

## Por qué es rápida

| Técnica | Efecto |
|---|---|
| Índice de **Everything** (si está abierto) | Mapa de una unidad completa en menos de 1 s, aunque tenga cientos de miles de archivos |
| Recorrido paralelo en Rust (si Everything no está) | Usa todos los núcleos y no depende de programas externos |
| Detección de **discos mecánicos** | Los HDD se leen de forma secuencial (sin saltos del cabezal) y los SSD en paralelo |
| **Caché de hashes** | Si un archivo no cambió, no se vuelve a leer: la segunda búsqueda de duplicados tarda segundos |

## Instalación

1. Descarga el `.zip` de la [última versión](https://github.com/FirePrometheus/Discos-Limpios/releases/latest) y descomprímelo donde quieras.
2. Abre `Discos-Limpios.exe`. No necesita instalación ni permisos de administrador. Usa WebView2, que ya viene con Windows 11.
3. *(Opcional, recomendado)* Para la velocidad máxima instala [Everything](https://www.voidtools.com/) y ejecuta `obtener-everything-sdk.ps1`, que descarga `Everything64.dll` desde el sitio oficial de voidtools y la deja junto al `.exe`:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\obtener-everything-sdk.ps1
   ```

   Sin la DLL, la app funciona igual con su propio recorrido paralelo.

Para anclarla a la barra de tareas: con la app abierta, haz clic derecho en su ícono y elige *Anclar a la barra de tareas*.

## Uso rápido

1. **Unidades y mapa**: pulsa *Analizar* en una unidad. Haz clic en los bloques para entrar a una carpeta.
2. **Duplicados**: agrega una o más carpetas y pulsa *Buscar duplicados*. *Marcar copias sobrantes* deja siempre una copia por grupo y nunca marca lo protegido.
3. **Cachés**: pulsa *Revisar cachés*, ajusta la antigüedad mínima y envía a la papelera lo que no necesites.
4. **Reglas**: edita lo que nunca se debe tocar y prueba cualquier ruta para ver si está protegida.

Las reglas se guardan en `%APPDATA%\io.github.fireprometheus.discoslimpios\config.json` y la caché de hashes en `hashes.json`, en la misma carpeta. Esta última se puede borrar cuando quieras.

## Compilar desde el código

Requisitos:
- [Rust](https://rustup.rs/) estable (MSVC)
- [Node.js](https://nodejs.org/) 20 o superior
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con *Desarrollo para escritorio con C++*

```powershell
git clone https://github.com/FirePrometheus/Discos-Limpios.git
cd Discos-Limpios
npm ci
npx tauri build --no-bundle      # o: .\compilar.ps1
```

El ejecutable queda en `src-tauri\target\release\discos-limpios.exe`. Para desarrollo con recarga: `npx tauri dev`.

La arquitectura está explicada en [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md).

## Hoja de ruta

- [ ] Lectura directa de la MFT de NTFS (velocidad tipo Everything sin depender de él)
- [ ] Vigilar cambios con el USN Journal para mantener el mapa al día
- [ ] Exportar resultados a CSV
- [ ] Interfaz en inglés

¿Ideas? Abre un [issue](https://github.com/FirePrometheus/Discos-Limpios/issues).

## Contribuir

Las contribuciones son bienvenidas. Lee [CONTRIBUTING.md](CONTRIBUTING.md) y el [Código de conducta](CODE_OF_CONDUCT.md). Para reportar una vulnerabilidad, sigue [SECURITY.md](SECURITY.md).

## Licencia

[MIT](LICENSE). Los componentes de terceros (fuentes, Tauri, SDK de Everything) se detallan en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

*Discos+Limpios no está afiliado a voidtools ni a Microsoft. Everything es un producto de voidtools.*

---

<a id="english"></a>
## English summary

**Discos+Limpios** ("Clean Disks") is a lightweight native Windows 11 app (Tauri 2 + Rust, ~10 MB) to see what uses your disk space, find verified duplicates and clean caches safely.

- Navigable treemap per drive and folder; uses the [Everything](https://www.voidtools.com/) index when available (a full drive in under a second), with a parallel Rust walker as fallback.
- Duplicate finder: size grouping, partial and full BLAKE3 hashing, a persistent hash cache, and sequential reads on HDDs.
- OneDrive-aware: cloud-only files are never downloaded.
- Protection rules (folders, keywords, extensions). Everything is sent to the Recycle Bin, never deleted permanently.

The interface is currently in Spanish. See the build instructions above. Licensed under MIT.
