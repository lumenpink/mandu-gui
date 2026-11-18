use egui::{Context, Event, Key, Modifiers, RawInput};
use mandu_core::refs::ReferenceMd;
use mandu_gui::ManduApp;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_gui_citation_modal_open_filter_toggle_and_insert() {
    let dir = tempdir().expect("tempdir");
    let note_path = dir.path().join("artigo_gui.md");
    let content = r#"---
title: "Artigo GUI"
ref_collections:
  - "Tese Doutorado"
---
Redigindo introdução: 
"#;
    fs::write(&note_path, content).expect("write note");

    let mut app = ManduApp::new_with_vault(Some(dir.path().to_path_buf()), Some(note_path));

    let db = app.db.as_ref().expect("db deve estar ativo");
    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec!["Tese Doutorado".to_string()],
    };
    let ref2 = ReferenceMd {
        citekey: "santos2023".to_string(),
        note_path: "refs/santos2023.md".to_string(),
        doi: None,
        title: "Algoritmos Distribuídos".to_string(),
        authors_json: Some("Santos, Carlos".to_string()),
        year: Some(2023),
        csl_yaml: None,
        collections: vec!["Sistemas Distribuídos".to_string()],
    };
    db.index_reference(&ref1).unwrap();
    db.index_reference(&ref2).unwrap();

    let ctx = Context::default();

    // 1. Modal deve iniciar fechado
    assert!(!app.state.is_citation_open);

    // 2. Acionar Ctrl+R
    let input = RawInput {
        events: vec![Event::Key {
            key: Key::R,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(
        app.state.is_citation_open,
        "Ctrl+R deve abrir o modal de citação na GUI"
    );
    assert!(
        app.citation.filter_by_collections,
        "Deve iniciar filtrando por coleções da nota"
    );
    assert_eq!(app.citation.results.len(), 1);
    assert_eq!(app.citation.results[0].citekey, "silva2024");

    // 3. Pressionar Tab para alternar para todas
    let input_tab = RawInput {
        events: vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_tab);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(
        !app.citation.filter_by_collections,
        "Tab deve alternar para todas as referências"
    );
    assert_eq!(app.citation.results.len(), 2);

    // 4. Pressionar Enter para inserir citação no buffer
    let input_enter = RawInput {
        events: vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..Default::default()
    };
    ctx.begin_pass(input_enter);
    app.handle_shortcuts(&ctx);
    let _ = ctx.end_pass();

    assert!(!app.state.is_citation_open, "Enter deve fechar o modal");
    assert!(app.is_dirty, "Buffer deve estar marcado como dirty");
    assert!(
        app.state.buffer.contains("@silva2024"),
        "Buffer deve conter a citação inserida: {}",
        app.state.buffer
    );
}
