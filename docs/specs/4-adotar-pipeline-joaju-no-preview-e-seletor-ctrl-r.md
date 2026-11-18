# Especificação Técnica — Adotar Pipeline Joaju no Preview e Seletor Ctrl+R (Ticket #4)

## 1. Contexto e Motivação
A interface gráfica de desktop do Mandu (`mandu-gui`), construída com `egui`/`eframe`, oferece renderização com aceleração gráfica para visualização e edição de notas.
Para manter a paridade com a TUI e o WebAssembly, a GUI precisa:
1. Oferecer um modal de seleção de citações bibliográficas via atalho `Ctrl+R`.
2. Respeitar as coleções declaradas no frontmatter do documento ativo (`ref_collections`), permitindo alternância rápida para todas as referências via tecla `Tab`.
3. Integrar a esteira Joaju (`prepare_markdown_pipeline`) no painel de visualização (`render_preview`), garantindo resolução de citações, expurgo de comentários `%%...%%` e estilização de callouts e destaques.

## 2. Decisões de Arquitetura

### 2.1 Modal de Citações na GUI (`egui::Window`)
- Em `src/lib.rs`:
  ```rust
  #[derive(Debug, Clone, Default)]
  pub struct CitationModalState {
      pub query: String,
      pub results: Vec<mandu_core::refs::ReferenceMd>,
      pub selected_index: usize,
      pub all_references: Vec<mandu_core::refs::ReferenceMd>,
      pub allowed_collections: Option<Vec<String>>,
      pub filter_by_collections: bool,
  }
  ```
- **Atalho e Teclado:**
  - `Ctrl + R` (ou `Cmd + R`): alterna a abertura do modal.
  - `Tab`: alterna entre `filter_by_collections` e irrestrito.
  - `Enter`: insere `@citekey` no buffer do editor e fecha o modal.
  - `Escape`: fecha o modal sem alterar o buffer.

### 2.2 Pipeline Joaju no `render_preview`
- Em `src/views.rs`:
  `render_preview(ui, state, references: Option<&HashMap<String, ReferenceMd>>)`
  O Markdown do documento é processado via `prepare_markdown_pipeline` antes da numeração de cabeçalhos e da análise de blocos pelo `PreviewEngine`.

## 3. Preservação de Manutenibilidade (Para Natasha)
- **Consistência de Interface:**
  A mesma lógica de filtro e o mesmo atalho (`Ctrl+R` com chave de escape no `Tab`) funcionam na TUI, GUI e Web, eliminando atrito cognitivo para os utilizadores e facilitando auditorias futuras.
- **Árvore de Decisão no Preview:**
  Optou-se por estender `ViewsState` com o campo `references: Option<HashMap<String, ReferenceMd>>`, preservando a assinatura pública `render_preview(ui, state)` sem quebrar os testes existentes de layout.
- **Preservação de Seleção no Tab:**
  Ao alternar filtros via `Tab`, o item selecionado (`selected_index`) é recalculado para manter a referência previamente ativa se ela estiver presente na nova listagem, evitando pulos arbitrários de seleção.

## 4. Validação e Quality Gate
- `cargo fmt --check`: aprovado.
- `cargo clippy --all-targets -- -D warnings`: 0 warnings, aprovado.
- `cargo test --test gui_citation_modal_and_preview_spec`: 4 testes aprovados (abertura, filtro por coleções, alternância via Tab, inserção com Enter, cancelamento com Escape, busca textual fuzzy, integração Joaju com referências).
- Todos os testes de integração e unitários do `mandu-gui` (24 testes) passando.

## 5. Encerramento e Próximos Passos
Ticket concluído com êxito na Fase 9. Todas as funcionalidades implementadas e verificadas no desktop GUI via egui.
Segue para implementação nos módulos `mandu-mobile` (Ticket #23) e `mandu-web` (Ticket #2).
