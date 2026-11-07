# Spec Ticket #1: Inicializar Repositório mandu-gui Desacoplado com egui/eframe

## 1. Contexto e Motivação
O repositório `mandu` original funcionava como um monorepo contendo múltiplos alvos (`mandu-core`, `mandu-cli`, `mandu-tui`, `mandu-gui`, `mandu-mobile`, `mandu-server`, `mandu-web`). Para garantir tempos de compilação rápidos, modularidade e desacoplamento conforme a norma GOST, o cliente desktop gráfico em `egui`/`eframe` passa a residir de forma autônoma no repositório `mandu-gui`.

## 2. Escopo da Solução
- Configurar `Cargo.toml` autônomo consumindo `mandu-core` do registro Gambi ou via workspace local.
- Remover dependências não utilizadas (`anyhow`).
- Manter suíte completa de testes de layout e integração interativa (`gui_layout_test.rs` e `gui_interactive_test.rs`).
- Implementar fluxo de CI/CD para compilação multi-alvo (`linux-amd64`, `linux-arm64`, `windows-amd64`) e publicação no Cloudflare R2 e catálogo da Banca via `rotate-downloads.py`.
- Garantir 100% de conformidade com GOST v2.0 (Lilya profile) e Gosplan hooks.

## 3. Critérios de Aceitação
- `cargo fmt -- --check`: Formatação em conformidade sem desvios.
- `cargo clippy --all-targets -- -D warnings`: Zero advertências.
- `cargo test --all-targets`: Todos os 15 testes de unidade e integração aprovados.
- `cccp check --strict`: Auditoria de conformidade GOST aprovada.

## 4. Laudo Técnico de Conclusão (Fase 8)
- Todos os testes de unidade e layout aprovados (9 em gui_layout_test, 8 em gui_interactive_test).
- Clippy e fmt com zero inconformidades.
- Auditoria CCCP estrita aprovada com 100% de conformidade.
