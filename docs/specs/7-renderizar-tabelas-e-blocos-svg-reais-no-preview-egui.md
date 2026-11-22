# Especificação Técnica: Feat #7 - Renderizar Tabelas e Blocos SVG Reais no Preview Egui

## Contexto e Problema
No `mandu-gui` (binário `mandu-desktop`), o painel de prévia estruturada (`src/views.rs`) exibia apenas um placeholder simplista para blocos gráficos:
`ui.label(format!("Bloco SVG ({}) bytes", svg.len()));`
Além disso, tabelas escritas em Markdown ou originadas de blocos canônicos `table` eram renderizadas como linhas de texto desestruturadas sem alinhamento visual de colunas.

Com a consolidação dos identificadores canônicos únicos no ecossistema (`table`, `pedigree`, `chem`, `lirica`, `wireframe`, `sequence`, `graph`, `typst`, `unfurl`) e a publicação do `mandu-core 0.1.0-dev.429`, o `mandu-gui` deve atualizar suas dependências e oferecer renderização real e enriquecida no preview de GPU.

## Arquitetura da Solução

### 1. Renderização Vetorial Nativa de SVG
- Integração do `egui_extras` com suporte à feature `svg`.
- Inicialização dos loaders de imagem via `egui_extras::install_image_loaders(cc.egui_ctx)`.
- Substituição do placeholder por `egui::Image::from_bytes(...)`, encapsulado em container estilizado com contraste adequado para visualização no tema escuro.

### 2. Renderização Estruturada de Tabelas
- Implementação de parser e renderizador de tabelas tabulares (`egui::Grid`) com listras alternadas (`.striped(true)`), cabeçalhos destacados com cor roxa acadêmica (`#bd93f9`), espaçamento horizontal/vertical consistente e suporte a alinhamento.
- Tratamento automático tanto de tabelas Markdown no segmento de texto quanto de blocos canônicos `table`.

## Para Natasha
Natasha, ao manter este código:
- O carregador de imagens do `egui_extras` converte os vetores SVG para malhas de vértices na GPU usando o backend `resvg`/`usvg`. O identificador de URI em `bytes://...` precisa ter sufixo `.svg` para que o decodificador identifique o MIME type vetorial corretamente.
- O fundo do container de diagramas científicos (heredogramas e fórmulas químicas) usa preenchimento claro propositalmente porque o SVG gerado pelo Joaju/pedtools contém linhas com traço preto (`stroke="black"`), garantindo visibilidade em qualquer tema do desktop.

## Alternativas Descartadas
- *Rasterizar SVG para PNG via CPU antes de entregar ao egui:* Descartado para economizar ciclos de CPU e preservar a nitidez infinita em monitores HiDPI/4K.
- *Renderizar tabelas como texto pré-formatado monospaçado:* Descartado por não respeitar alinhamento responsivo de células em fontes proporcionais.

## Validação
- Testes automatizados em `tests/gui_tables_and_svg_preview_spec.rs` validando o parser de linhas tabulares (`parse_table_rows`) e a eliminação do placeholder cru de bytes em benefício da renderização visual real.
- Suíte completa de testes de `mandu-gui` (`cargo test`) aprovada com 100% de sucesso em todos os alvos.
- Conformidade estrita com `cargo fmt --check` e linter `cargo clippy --all-targets -- -D warnings` sem avisos.
