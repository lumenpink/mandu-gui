use mandu_gui::{has_graphic_display_env, should_use_tui};

#[test]
fn test_should_use_tui_decision() {
    // When forced via --tui, always use TUI regardless of display presence
    assert!(should_use_tui(true, true));
    assert!(should_use_tui(true, false));

    // When not forced, use TUI only if no display is available (headless)
    assert!(should_use_tui(false, false));
    assert!(!should_use_tui(false, true));
}

#[test]
fn test_has_graphic_display_env() {
    assert!(!has_graphic_display_env(None, None));
    assert!(!has_graphic_display_env(Some(""), Some("")));
    assert!(has_graphic_display_env(Some(":0"), None));
    assert!(has_graphic_display_env(None, Some("wayland-0")));
    assert!(has_graphic_display_env(Some(":0"), Some("wayland-0")));
}

#[test]
fn test_mutation_display_whitespace_and_empty_variants() {
    assert!(!has_graphic_display_env(Some("   "), None));
    assert!(!has_graphic_display_env(None, Some(" \t\n ")));
    assert!(!has_graphic_display_env(Some("  "), Some(" \n ")));

    assert!(has_graphic_display_env(Some("   "), Some("wayland-1")));
    assert!(has_graphic_display_env(Some(":1.0"), Some("   ")));
}

#[test]
fn test_mutation_has_graphic_display_runtime() {
    // Calling runtime function should not panic regardless of environment
    let _ = mandu_gui::has_graphic_display();
}
