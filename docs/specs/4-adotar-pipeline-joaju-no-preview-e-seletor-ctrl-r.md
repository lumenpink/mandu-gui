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
