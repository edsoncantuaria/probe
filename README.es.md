# Probe

[English](README.md) · [Português](README.pt-BR.md) · Español

Cliente HTTP nativo para quien envía una petición a la vez y quiere dejarla bien. Importa cURL, Postman y OpenAPI, guarda secretos en el llavero del sistema, firma webhooks y exporta una petición como prueba. Sin cuenta, sin nube, sin telemetría.

![Probe: envío de una petición, la respuesta, el diálogo de quitar, portugués y el tema Luz de día](docs/assets/preview.gif)

| Cianotipia (oscuro) | Luz de día (claro) |
| --- | --- |
| ![Cianotipia](docs/screenshots/workbench-es-blueprint-tiny-skia.png) | ![Luz de día](docs/screenshots/workbench-es-daylight-tiny-skia.png) |

## Inicio rápido

Requisitos: Rust 1.88+ (edición 2024). En Linux, las bibliotecas de desarrollo X11/Wayland de iced y `libdbus-1-dev` para el llavero.

```console
$ cargo run --release -p probe
```

La primera ejecución abre un workspace de demostración (una tienda, el contrato de la API de despacho y un receptor de webhooks). Pulsa **Iniciar servidor de eco local**, elige una petición y pulsa **Enviar**: la demostración solo llega a `127.0.0.1:8787`.

Salida esperada al verificar la compilación:

```console
$ cargo test --workspace
test result: ok. 22 passed   (app: UI, contraste del tema, geometría del ping)
test result: ok. 34 passed   (core: formatos, variables, firma, casete, i18n, store)
test result: ok. 9 passed    (core: fixtures contra un servidor TCP local)
test result: ok. 3 passed    (guardas de la landing)
```

## Qué valida

- Variables: un `{{nombre}}` sin definir bloquea el envío con un mensaje; un secreto sin valor guardado es un error, nunca una cadena vacía.
- Los secretos viven en el llavero del sistema (Secret Service / Credential Manager). Una prueba demuestra que el valor no está en el JSON del workspace; el cURL copiado, las colecciones y los casetes conservan `{{nombre}}`.
- Firma y verificación de Standard Webhooks (HMAC-SHA256 sobre `id.timestamp.body`, `v1,<base64>`, tolerancia de 300 s), comprobadas contra una firma generada de forma independiente con `hmac` de Python (`fixtures/contracts/59`).
- Importación OpenAPI 3.x JSON/YAML (`{id}` pasa a `{{id}}`, cuerpos esqueleto desde schemas) y exportación mínima fiel que rechaza orígenes mezclados.
- Solo se envían `http://` y `https://`; respuestas limitadas a 5 MB.
- Cada texto de la interfaz existe en inglés, portugués y español (una prueba falla si falta); los colores de texto y estado cumplen WCAG AA en ambos temas (calculado, no a ojo).
- 68 pruebas automatizadas, incluidas pruebas headless de la interfaz iced e imágenes de captura en tres idiomas y dos temas.

## Funciones

- Editor de método, URL, cabeceras y cuerpo; respuesta JSON formateada con estado, tiempo y tamaño
- Colecciones, historial (últimas 50) y un entorno con variables normales y secretas
- Importar: comando cURL, Postman v2.1, OpenAPI 3.x, archivo de colección de Probe
- Exportar: archivo de colección de Probe, OpenAPI (JSON), copiar como cURL, petición/respuesta como casete de prueba
- Servidor de eco local para demostraciones en `127.0.0.1`
- English, Português (Brasil), Español; Cianotipia (oscuro) y Luz de día (claro)
- Las confirmaciones usan un diálogo propio de la app; sin `alert`/`confirm` nativos

## Cómo probar

```console
$ make check    # cargo fmt --check, clippy -D warnings, cargo test --workspace
```

Actualizar el GIF y la tarjeta social: `make preview` (capturas deterministas, sin grabar pantalla).

## Qué no es Probe

No es una plataforma de equipos (sin sincronización ni workspaces compartidos), ni una prueba de carga, ni un servidor de mocks. Envía una petición a la vez desde tu máquina y ayuda a mantenerla correcta.

## Límites

Probado solo en Linux; Windows lo compila el CI pero no lo he ejercitado. Aún no hay binarios empaquetados (sin release de cargo-dist). Los contratos de demostración en `fixtures/contracts` son espejos fechados el 2026-12-05, no APIs vivas.

Fuentes: Ubuntu (Ubuntu Font Licence) y DM Mono (SIL OFL), ver `OFL-*.txt`. Licencia: MIT.
