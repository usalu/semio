//! 📖️ The compiled `repo` renders proper help pages for the raw native verbs in both languages, exit 0.
use std::process::Command;

fn help(arguments: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_repo")).args(arguments).output().expect("the repo binary starts");
    (output.status.code().unwrap(), String::from_utf8(output.stdout).unwrap(), String::from_utf8(output.stderr).unwrap())
}

fn assert_page(arguments: &[&str], needles: &[&str]) {
    let (code, out, err) = help(arguments);
    assert_eq!(code, 0, "{arguments:?}: {err}");
    for needle in needles { assert!(out.contains(needle), "{arguments:?}: {needle} missing in {out}"); }
    assert!(!out.contains("door.runtime") && !err.contains("door.runtime"), "{arguments:?}");
}

#[test]
fn format_renders_its_help_page_in_both_languages() {
    assert_page(&["format", "--help", "--language", "en"], &["Usage:", "format [--check | --write | --all] [paths]", "Checks the changed files"]);
    assert_page(&["format", "-h", "--language=de"], &["Verwendung:", "format [--check | --write | --all] [paths]", "Prüft die geänderten Dateien"]);
}

#[test]
fn schema_renders_its_help_page_with_the_subcommands_in_both_languages() {
    assert_page(&["schema", "--help", "--language=en"], &["Usage:", "Commands:", "generate", "twins", "runtime-graph"]);
    assert_page(&["schema", "--help", "--language=de"], &["Verwendung:", "Schema-Katalog erzeugen", "generate", "twins"]);
}

#[test]
fn every_schema_subcommand_renders_its_own_help_page() {
    for sub in ["generate", "check", "verify", "audit", "docs", "entries", "oracle", "parsers", "twins", "compile", "test", "runtime-graph"] {
        assert_page(&["schema", sub, "--help", "--language=en"], &["Usage:", sub]);
        assert_page(&["schema", sub, "--help", "--language=de"], &["Verwendung:", sub]);
    }
}

#[test]
fn lint_renders_its_help_page() {
    assert_page(&["lint", "--help", "--language=en"], &["Usage:", "lint [repo]"]);
    assert_page(&["lint", "--help", "--language=de"], &["Verwendung:", "Lint-Graphen"]);
}

#[test]
fn the_language_flag_works_before_the_verb_too() {
    assert_page(&["--language=de", "format", "-h"], &["Verwendung:", "Prüft die geänderten Dateien"]);
    assert_page(&["--language", "en", "format", "--help"], &["Usage:", "Checks the changed files"]);
    assert_page(&["--language=de", "schema", "--help"], &["Verwendung:", "Schema-Katalog erzeugen", "generate"]);
    assert_page(&["--language=en", "schema", "twins", "--help"], &["Usage:", "twins"]);
    assert_page(&["--language=de", "lint", "--help"], &["Verwendung:", "Lint-Graphen"]);
}


#[test]
fn root_hygiene_accepts_language_on_either_side_of_the_route() {
    assert_page(&["verify", "root-hygiene", "--help", "--language", "en"], &["Usage:", "repo verify root-hygiene"]);
    assert_page(&["--language=de", "verify", "root-hygiene", "-h"], &["Aufruf:", "repo verify root-hygiene"]);
    assert_page(&["verify", "--language=de", "root-hygiene", "-h"], &["Aufruf:", "repo verify root-hygiene"]);

    let (code, out, err) = help(&["verify", "root-hygiene", "--unknown", "--language=en"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(err.contains("Usage: repo verify root-hygiene"), "{err}");
}
