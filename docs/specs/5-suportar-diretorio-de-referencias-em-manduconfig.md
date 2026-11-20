# Especificação 5: Suportar Diretório de Referências em ManduConfig no Desktop

- **ID do Ticket:** #5
- **Status:** Em Andamento (DD-TDD Fase 3)
- **Autora:** Lumen
- **Alinhamento:** GOST 3.0.0 (Rust)

## 1. Contexto & Motivação
O Mandu GUI provê a interface desktop gráfica em egui/eframe. Ao carregar o cofre em `new_with_vault`, ele indexa as notas e referências no banco SQLite local.
Este ticket integra o carregamento de `ManduConfig` para que diretórios customizados de referências definidos no cofre (`[references] dir`) sejam indexados e exibidos no modal de citações desktop (`Ctrl+R` / `Cmd+R`).

## 2. Decisões Arquiteturais (Para Natasha)
- Carregar `ManduConfig::load_hierarchical(vault_path.as_deref())` em `ViewsState::new_with_vault`.
- Utilizar `extract_reference_from_note_with_custom_dir(note, custom_refs_dir)`.

## 3. Requisitos Técnicos
1. Em `src/lib.rs`:
   - Resolver `custom_refs_dir` de `ManduConfig`.
   - Passar para `extract_reference_from_note_with_custom_dir`.
2. Testes:
   - Adicionar teste em `tests/gui_citation_modal_and_preview_spec.rs` validando que notas de referência em diretório configurado em `.mandu/config.toml` são indexadas no banco e listadas no modal desktop.
