use super::*;

fn text(root: &std::path::Path, language: &str, args: &[&str]) -> (i32, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let arguments: Vec<String> = args.iter().map(|word| (*word).to_owned()).collect();
    let never = || false;
    let code = run(&Context { root, language, cancelled: &never }, &arguments, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn a_repository_without_a_catalog_is_refused_in_both_languages() {
    let root = std::env::temp_dir().join(format!("semio-stdio-empty-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    for language in ["en", "de"] {
        let (code, out, err) = text(&root, language, &["ledger"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("[stdio] "), "{err}");
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn gate_words_are_closed() {
    assert!(GATES.split('|').all(|word| ["ledger", "quick", "long", "exhaustive", "schema-parity", "standards-coverage", "codec", "mutation-law", "inference", "runtime", "fuzz", "cross-platform"].contains(&word)));
}
