# Prompt 01: desbloquear rats-music e rats-chatgpt

Relatório da auditoria e da implementação da etapa 1 do plano
`prompts/01-desbloquear-music-e-chatgpt.md` (18/12/2026).

## Estado encontrado em 19/12/2026

- O contrato de eventos já estava na `develop` e na `main`: `Event::Text`,
  `Event::Composition`, `Event::Paste`, `Event::ClipboardError` e
  `Event::DroppedFile` (PR #1, commit `db298a7`). A tag `v0.1.0` foi publicada
  a partir da `main` depois dos PRs #2, #3 e #5. O PR #4 foi fechado sem merge,
  substituído pelo #5.
- Não havia PRs abertos, issues ou revisões registradas. O CI estava verde em
  `develop`, `main` e na release.
- Faltava: testes dos eventos novos, a definição do fechamento da composição e
  das fronteiras UTF-8, o Rust 1.92 no CI e a atualização de README e
  CHANGELOG.
- O clone local tinha trabalho não commitado (`src/routing.rs`,
  `src/shortcut.rs`, `Bindings::entries` e Serde), preservado em stash e numa
  ref de backup. Ele não é exigido pelos consumidores e segue em PR próprio.

## Matriz de requisitos

| Requisito | Situação |
| --- | --- |
| `Event::Text` | Implementado no PR #1. Testes adicionados neste PR. |
| `Event::Composition` | Implementado no PR #1. Fechamento e UTF-8 definidos e testados neste PR. |
| `Event::ClipboardError` | Implementado no PR #1. Testes adicionados neste PR. |
| Preservar `Paste`, `Key`, `Chord`, `Bindings` | Preservado. Nenhuma API removida ou alterada. |
| Integrar só o exigido pelos consumidores | Cumprido. Atalhos configuráveis ficaram para PR próprio. |
| `match` exaustivos nos consumidores | Verificado: rats-music usa `if let` e rats-chatgpt usa braço `_`. |
| Mesmo `rats_input::Event` em runtime, widgets e adaptadores | Em andamento fora deste repositório (branches `feat/rtm-*-compat`). O rats-widgets-core tem um `Event` próprio. |
| Rust 1.92 e estável no CI | Job `msrv (Rust 1.92)` adicionado. |
| Changelog, referência de API, Sphinx e Rustdoc | Atualizados neste PR. |
| Validação integrada com rats-music e rats-chatgpt | Bloqueada pelas etapas 2A, 2B e 3 e pelo `app_dirs` do rats-config. |

## Contrato da composição IME

`text` substitui a composição anterior por inteiro. `cursor` é `(início, fim)`
em bytes, em fronteiras UTF-8, com `início <= fim <= text.len()`, ou `None`.
Texto vazio com `cursor: None` encerra a composição sem inserir nada; o texto
confirmado chega depois como `Event::Text`. Essa é a convenção que o adaptador
do rats-wgpu já usa para `Ime::Disabled`.

## Compatibilidade

Nenhuma API pública mudou. As alterações são de documentação, testes e CI.
`Event` continua sem `#[non_exhaustive]`; adotar o atributo quebraria a API e
fica para uma versão 0.2.0, se aprovada.

## Resultado

- PR #6: contrato da composição, testes dos eventos, job `msrv (Rust 1.92)`
  e documentação.
- PR #7: atalhos configuráveis vindos do clone local (`Router`, `Shortcut`,
  `FromStr`/`Display` de `Chord`), com capitalização preservada, teclas de
  função de F1 a F24 e Serde como feature opcional.
- Versão 0.1.1 promovida para a `main` e publicada como `v0.1.1`.

## Pendências

- Validar rats-music e rats-chatgpt quando runtime, widgets, terminal e wgpu
  forem integrados (etapas 2A, 2B e 3) e o `app_dirs` do rats-config for
  publicado.
- Tornar o check `msrv (Rust 1.92)` obrigatório na proteção da `develop` e da
  `main`.
