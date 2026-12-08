## Qué cambia

<!-- Describe el cambio y por qué. Enlaza el issue si existe: "Cierra #123" -->

## Cómo lo probaste

<!-- Unidades o carpetas usadas, cantidad aproximada de archivos, tiempos, SSD/HDD, con o sin Everything -->

## Lista de verificación

- [ ] Compila con `npx tauri build --no-bundle`.
- [ ] `cargo fmt` aplicado y sin advertencias nuevas de `cargo clippy`.
- [ ] Toda eliminación pasa por la Papelera y por `Protector::reason` en el motor.
- [ ] No se abren ni descargan archivos de OneDrive que están solo en la nube.
- [ ] `CHANGELOG.md` actualizado (sección *Sin publicar*).
- [ ] Las capturas no muestran datos privados.
