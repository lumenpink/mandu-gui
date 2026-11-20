# Spec 6: Atualizar Mandu-Core e Mandu-Tui e Expurgar Paths Relativos

## Contexto e Motivação
Em containers de CI do Forgejo (`/workspace/lumen/<repo>`), repositórios irmãos não estão presentes no disco. O apontamento `path = "../mandu/crates/mandu-core"` e `path = "../mandu/crates/mandu-tui"` em `Cargo.toml` quebra a esteira automatizada.

As versões canônicas de `mandu-core` e `mandu-tui` contendo as rotas e tipos de referência foram publicadas sob a versão `0.1.0-dev.421` no sparse registry `gambi`.

## Árvore de Decisão
- **Alternativa A (Descartada):** Clonar repositório `mandu` em step prévio da CI.
  - *Problema:* Acoplamento desnecessário e lentidão na esteira.
- **Alternativa B (Descartada):** Submódulo Git para `mandu`.
  - *Problema:* Dificulta gestão de branches e histórico para Natasha.
- **Alternativa Escolhida:** Consumir diretamente as crates publicadas no registry `gambi` (`mandu-core = { version = "=0.1.0-dev.421", registry = "gambi", default-features = true }` e `mandu-tui = { version = "=0.1.0-dev.421", registry = "gambi" }`), expurgando qualquer referência a paths locais.

## Plano de Execução
1. Atualizar `Cargo.toml` para utilizar as versões canônicas do registry `gambi`.
2. Atualizar `Cargo.lock` e validar compilação (`cargo check`, `cargo test`).
3. Validar qualidade de código (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`).

## Laudo de Validação
- Compilação validada contra sparse registry gambi sem diretórios locais.
- Execução de 29 testes unitários e de integração concluída com 100% de sucesso.
- Formatação e linters (`cargo fmt`, `cargo clippy`) aprovados com zero advertências.
- Ciclo DD-TDD finalizado e pronto para integracao no branch principal.
