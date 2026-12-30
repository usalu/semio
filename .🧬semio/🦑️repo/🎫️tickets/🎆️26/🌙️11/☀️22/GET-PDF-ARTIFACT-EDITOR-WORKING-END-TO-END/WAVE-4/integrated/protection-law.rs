/// 🔐️ The Protect dialog asks for both passwords, and the file written with what it submits opens only with one of them; the pypdf oracle reads it from `SEMIO_PDF_PROTECTION_OUTPUT`.
#[test]
fn the_protect_dialog_asks_for_the_passwords_and_the_saved_file_needs_them() {
    let fixture = fixture();
    let (user, owner) = (fixture["export"]["password"].as_str().unwrap(), fixture["export"]["owner"].as_str().unwrap());
    let dialog = protection_dialog();
    let asked: Vec<&str> = dialog.args.iter().map(|argument| argument.id.as_str()).collect();
    for id in ["text", "extra", "object"] {
        assert!(asked.contains(&id), "the dialog asks for {id}: {asked:?}");
    }
    let mut snapshot = document(&["Secret"]);
    run(&mut snapshot, "set-encryption", &[("extra", text(user)), ("object", text(owner)), ("text", text("aes256"))]).unwrap();
    let file = encode_pdf(&snapshot).unwrap();
    assert_eq!(oracle::reference_authentication(&file, "").unwrap(), (false, false));
    assert_eq!(oracle::reference_authentication(&file, user).unwrap(), (true, false));
    if let Some(directory) = std::env::var_os("SEMIO_PDF_PROTECTION_OUTPUT") {
        std::fs::write(std::path::Path::new(&directory).join("protected.pdf"), file).unwrap();
    }
}
