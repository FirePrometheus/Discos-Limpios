# Política de seguridad

## Versiones con soporte

| Versión | Soporte |
|---|---|
| 2.x | ✅ |
| < 2.0 | ❌ |

## Reportar una vulnerabilidad

**No abras un issue público para problemas de seguridad.**

Usa el reporte privado de GitHub: pestaña **Security**, luego **Report a vulnerability** en este repositorio. Incluye:

- Descripción del problema y su impacto.
- Pasos para reproducirlo (versión de Windows y de la app).
- Si es posible, una propuesta de solución.

Recibirás una respuesta inicial en un plazo de 7 días. Una vez corregido el problema, se publicará una nueva versión y se reconocerá tu aporte, si así lo deseas.

## Alcance

Son especialmente relevantes los problemas que permitan:

- Eliminar archivos sin pasar por la Papelera o saltarse las reglas de protección.
- Leer o descargar archivos de OneDrive que están solo en la nube.
- Ejecutar código a través de rutas o nombres de archivo manipulados.
- Cargar una `Everything64.dll` maliciosa (la app solo la busca junto a su propio ejecutable).
