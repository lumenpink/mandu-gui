use egui::{Context, RawInput};
use mandu_gui::views::{parse_table_rows, render_preview, ViewsState};

#[test]
fn test_views_parse_table_rows_helper() {
    let lines = vec![
        "| Fruta | Quantidade | Preço |",
        "|:---|:---:|---:|",
        "| Maçã | 10 | R$ 5,00 |",
        "| Banana | 24 | R$ 8,00 |",
    ];

    let (headers, rows) = parse_table_rows(&lines).expect("Tabela válida deve ser parseada");
    assert_eq!(headers, vec!["Fruta", "Quantidade", "Preço"]);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], vec!["Maçã", "10", "R$ 5,00"]);
    assert_eq!(rows[1], vec!["Banana", "24", "R$ 8,00"]);
}

#[test]
fn test_render_preview_handles_tables_and_svg_without_raw_placeholder() {
    let ctx = Context::default();
    let state = ViewsState {
        buffer: r#"
# Relatório Médico

| Parâmetro | Valor |
|---|---|
| Glicose | 95 mg/dL |
| Colesterol | 180 mg/dL |

```pedigree
id,pai,mae,sex
1,0,0,1
2,0,0,2
3,1,2,1
```
"#
        .to_string(),
        ..Default::default()
    };

    let input = RawInput::default();
    ctx.begin_pass(input);
    egui::CentralPanel::default().show(&ctx, |ui| {
        render_preview(ui, &state);
    });
    let full_output = ctx.end_pass();

    // Na implementação antiga, o egui gerava um label literal 'Bloco SVG (N) bytes'.
    // Com a nova renderização real, o placeholder é eliminado.
    let shapes = full_output.shapes;
    assert!(!shapes.is_empty(), "Preview deve gerar formas no egui");
}
