# Spec Ticket #2: Embutir TUI e Fallback Headless no mandu-gui

## 1. Contexto e Motivação
O binário desktop `mandu-gui` é distribuído para ambientes com interface gráfica (X11 / Wayland). No entanto, usuários em sessões remotas via SSH, servidores headless ou usuários que preferem acionar a interface de terminal diretamente pelo binário desktop necessitam da capacidade de executar o Mandu em modo terminal (TUI) sem depender do pacote `mandu` puro. Como a biblioteca `mandu-tui` é leve e não embute o compilador Typst pesado em tempo de compilação, embutir `mandu-tui` no `mandu-gui` fornece uma experiência desktop unificada com custo desprezível de footprint binário.

## 2. Escopo da Solução
- Adicionar dependência `mandu-tui` (do registro gambi) no `Cargo.toml`.
- Adicionar flag `--tui` no CLI do `mandu-gui`.
- Implementar detecção de servidor gráfico através de variáveis de ambiente (`DISPLAY` e `WAYLAND_DISPLAY`).
- Implementar lógica de despacho:
  - Se `--tui` for passado, invocar `mandu_tui::run(vault, file)`.
  - Se nem `DISPLAY` nem `WAYLAND_DISPLAY` estiverem definidos ou forem vazios (ambiente headless), executar automaticamente o fallback para a TUI embutida com aviso explicativo.
  - Se houver servidor gráfico, iniciar a interface gráfica `egui`/`eframe`.
- Expor funções utilitárias no `lib.rs`: `has_graphic_display()`, `should_use_tui(force_tui: bool, has_display: bool)`.

## 3. Critérios de Aceitação
- `cargo fmt -- --check`: Formatação em conformidade sem desvios.
- `cargo clippy --all-targets -- -D warnings`: Zero advertências.
- `cargo test --all-targets`: Todos os testes unitários e de integração aprovados.
- Testes cobrindo:
  - Resolução do modo de execução (`should_use_tui(true, true)` -> true, `should_use_tui(false, false)` -> true, `should_use_tui(false, true)` -> false).
  - Flags de linha de comando aceitando `--tui`.
- `cccp check --strict`: Auditoria de conformidade GOST aprovada com 100%.
