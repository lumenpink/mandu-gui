use mandu_gui::desktop_binary_name;

#[test]
fn test_desktop_binary_canonical_name() {
    assert_eq!(desktop_binary_name(), "mandu-desktop");
}
