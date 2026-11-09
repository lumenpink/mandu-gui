use mandu_gui::desktop_binary_name;

#[test]
fn test_desktop_binary_canonical_name() {
    assert_eq!(desktop_binary_name(), "mandu-desktop");
}

#[test]
fn test_mutation_desktop_binary_name_immutability() {
    let name = desktop_binary_name();
    assert!(!name.is_empty());
    assert!(name.starts_with("mandu-"));
    assert_eq!(name.len(), 13);
}

#[test]
fn test_mutation_package_and_desktop_names() {
    assert_eq!(mandu_gui::package_name(), "mandu-gui");
    assert_eq!(mandu_gui::desktop_binary_name(), "mandu-desktop");
}
