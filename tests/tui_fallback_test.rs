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
