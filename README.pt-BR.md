# Probe

[English](README.md) · Português · [Español](README.es.md)

Cliente HTTP nativo para quem envia um pedido por vez e quer deixá-lo certo. Importe cURL, Postman e OpenAPI, guarde segredos no cofre do sistema, assine webhooks e exporte um pedido como teste. Sem conta, sem nuvem, sem telemetria.

![Probe: envio de um pedido, a resposta, o diálogo de remoção, português e o tema Luz do dia](docs/assets/preview.gif)

| Cianotipo (escuro) | Luz do dia (claro) |
| --- | --- |
| ![Cianotipo](docs/screenshots/workbench-pt-BR-blueprint-tiny-skia.png) | ![Luz do dia](docs/screenshots/workbench-pt-BR-daylight-tiny-skia.png) |

## Início rápido

Requisitos: Rust 1.88+ (edição 2024). No Linux, as bibliotecas de desenvolvimento X11/Wayland do iced e `libdbus-1-dev` para o cofre.

```console
$ cargo run --release -p probe
```

A primeira execução abre um workspace de demonstração (uma loja, o contrato da API de despacho e um receptor de webhooks). Aperte **Iniciar servidor de eco local**, escolha um pedido e aperte **Enviar**: a demonstração só alcança `127.0.0.1:8787`.

Saída esperada ao conferir o build:

```console
$ cargo test --workspace
test result: ok. 22 passed   (app: UI, contraste do tema, geometria do ping)
test result: ok. 34 passed   (core: formatos, variáveis, assinatura, cassete, i18n, store)
test result: ok. 9 passed    (core: fixtures contra um servidor TCP local)
test result: ok. 3 passed    (guardas da landing)
```

## O que valida

- Variáveis: um `{{nome}}` indefinido bloqueia o envio com mensagem; segredo sem valor guardado é erro, nunca string vazia.
- Segredos ficam no cofre do sistema (Secret Service / Credential Manager). Um teste prova que o valor não está no JSON do workspace; cURL copiado, coleções e cassetes mantêm `{{nome}}`.
- Assinatura e verificação de Standard Webhooks (HMAC-SHA256 sobre `id.timestamp.body`, `v1,<base64>`, tolerância de 300 s), conferidas contra uma assinatura gerada de forma independente com `hmac` do Python (`fixtures/contracts/59`).
- Importação OpenAPI 3.x JSON/YAML (`{id}` vira `{{id}}`, corpos-esqueleto a partir de schemas) e exportação mínima fiel que recusa origens misturadas.
- Só `http://` e `https://` são enviados; respostas limitadas a 5 MB.
- Todo texto da interface existe em inglês, português e espanhol (um teste falha se faltar); cores de texto e status atendem WCAG AA nos dois temas (calculado, não a olho).
- 68 testes automatizados, incluindo testes headless da interface iced e imagens de captura em três idiomas e dois temas.

## Recursos

- Editor de método, URL, cabeçalhos e corpo; resposta JSON formatada com status, tempo e tamanho
- Coleções, histórico (últimos 50) e um ambiente com variáveis comuns e secretas
- Importar: comando cURL, Postman v2.1, OpenAPI 3.x, arquivo de coleção do Probe
- Exportar: arquivo de coleção do Probe, OpenAPI (JSON), copiar como cURL, pedido/resposta como cassete de teste
- Servidor de eco local para demonstrações em `127.0.0.1`
- English, Português (Brasil), Español; Cianotipo (escuro) e Luz do dia (claro)
- Confirmações usam um diálogo do próprio app; nada de `alert`/`confirm` nativos

## Como testar

```console
$ make check    # cargo fmt --check, clippy -D warnings, cargo test --workspace
```

Atualizar o GIF e o cartão social: `make preview` (capturas determinísticas, sem gravação de tela).

## O que o Probe não é

Não é uma plataforma de times (sem sincronização nem workspaces compartilhados), nem teste de carga, nem servidor de mocks. Ele envia um pedido por vez a partir da sua máquina e ajuda a manter esse pedido correto.

## Limites

Testado só no Linux; o Windows é compilado pelo CI mas não foi exercitado por mim. Ainda não há binários empacotados (sem release do cargo-dist). Os contratos de demonstração em `fixtures/contracts` são espelhos datados de 2026-12-05, não APIs vivas.

Fontes: Ubuntu (Ubuntu Font Licence) e DM Mono (SIL OFL), ver `OFL-*.txt`. Licença: MIT.
