# Spec Ticket #3: Renomear Binário para mandu-desktop

## 1. Contexto e Motivação
Com a consolidação do executável `mandu` como a aplicação direta e exclusiva de terminal (TUI) no ecossistema, o cliente gráfico híbrido (GPU egui + fallback TUI) deve adotar o nome canônico `mandu-desktop`. Essa distinção elimina confusão para usuários de terminal e adota a convenção consagrada do ecossistema Linux/desktop (ex.: `telegram-desktop`).

## 2. Escopo da Solução
- Configurar o target binário em `Cargo.toml` como `[[bin]] name = "mandu-desktop"`.
- Opcionalmente fornecer `[[bin]] name = "mandu-gui"` como alias apontando para o mesmo entrypoint `src/main.rs` para retrocompatibilidade.
- Atualizar metadados do CLI no comando `clap` de `src/main.rs` para refletir `name = "mandu-desktop"`.
- Expor constante ou helper canônico de nome de binário `desktop_binary_name()` no crate `mandu_gui`.
- Atualizar a esteira `.forgejo/workflows/ci.yml` para compilar e empacotar `mandu-desktop` nos pacotes de distribuição.

## 3. Critérios de Aceitação
- `cargo fmt -- --check`: Formatação em conformidade sem desvios.
- `cargo clippy --all-targets -- -D warnings`: Zero advertências.
- `cargo test --all-targets`: Todos os testes unitários e de integração aprovados.
- Teste confirmando a identificação do executável desktop e consistência de comandos.
- `cccp check --strict`: Auditoria Gosplan 100% aprovada.
