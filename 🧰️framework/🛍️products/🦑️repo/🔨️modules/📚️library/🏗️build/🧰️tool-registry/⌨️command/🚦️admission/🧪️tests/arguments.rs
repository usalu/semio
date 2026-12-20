//! 🧪️ Checks exact native ownership of the public tool exec grammar.
use super::*;

fn select(args: &[String]) -> Invocation<'_> {
    arguments(args, &|_| None, |_, _| true)
}

#[test]
fn rejects_every_shared_option_boundary_before_the_literal_tail() {
    let rows: Vec<Vec<String>> = serde_json::from_str(include_str!("../../🧪️tests/option-boundary.json")).unwrap();
    for row in rows {
        let args = ["tools", "exec"].map(String::from).into_iter().chain(row)
            .chain(["--", "--help", "--workers=fake", "", "🎫️"].map(String::from)).collect::<Vec<_>>();
        assert!(matches!(select(&args), Invocation::Invalid(None)), "{args:?}");
    }
}

#[test]
fn distinguishes_help_routing_from_syntax_and_registered_tool_errors() {
    for words in [
        &["tools", "exec", "cc", "--help"][..], &["--service", "tools", "exec"],
        &["tools", "list"], &["tools", "exec", "--language"],
    ] {
        assert!(matches!(select(&words.iter().map(|word| word.to_string()).collect::<Vec<_>>()), Invocation::Unclaimed), "{words:?}");
    }
    let semantic = ["tools", "exec", "--capture-tool-v1", "--light", "unregistered"].map(String::from);
    assert!(matches!(select(&semantic), Invocation::Invalid(Some("unregistered"))));
    let grammar = ["tools", "exec", "--expect-tool-probe=", "--expect-tool-probe=x", "cc"].map(String::from);
    assert!(matches!(select(&grammar), Invocation::Invalid(None)));
}

#[test]
fn separates_global_selections_local_values_and_the_child_tail() {
    let args = ["--language", "de", "tools", "exec", "--expect-tool-probe", "sample", "--cwd", "-directory",
        "cc", "--capture-tool-v1", "--workers=off", "--", "--help", "", "🎫️"].map(String::from);
    let Invocation::Ready(parsed) = select(&args) else { panic!("native tool syntax refused"); };
    assert_eq!((parsed.tool, parsed.cwd, parsed.expected, parsed.tail), ("cc", Some("-directory"), Some(("sample", false)), &args[12..]));
}

#[test]
fn rustc_metadata_queries_use_exact_argument_admission() {
    let registry: RegistryValue = serde_json::from_str(include_str!(
        "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🔣️.json"
    )).unwrap();
    let fixture: RegistryValue = serde_json::from_str(include_str!(
        "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🧪️tests/🧫️fixtures/🎟️capacity.json"
    )).unwrap();
    let compiler = owner(&registry, "rustc", false).unwrap();
    for row in array(&fixture["cases"]).iter().filter(|row| row["command"] == "rustc") {
        let args = array(&row["arguments"]).iter().map(|value| text(value).to_owned()).collect::<Vec<_>>();
        let request = Some((text(&row["operation"]), text(&row["kind"])));
        assert_eq!(declared_request(&registry, compiler, "rustc", &args, true), request, "{args:?}");
        assert_eq!(declared_request(&registry, compiler, "rustc", &args, false), request, "{args:?}");
        for platform in ["darwin", "linux"] {
            assert_eq!(admitted_here(&registry, compiler, "rustc", &args, platform, true),
                row["lightExempt"] == true, "{platform}: {args:?}");
            assert!(!admitted_here(&registry, compiler, "rustc", &args, platform, false), "{platform}: {args:?}");
        }
    }
}

#[test]
fn uv_light_only_exempts_its_exact_version_query() {
    let registry: RegistryValue = serde_json::from_str(include_str!(
        "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🔣️.json"
    )).unwrap();
    let cases: RegistryValue = serde_json::from_str(include_str!("uv-light.json")).unwrap();
    let uv = owner(&registry, "uv", false).unwrap();
    for row in array(&cases) {
        let args = array(&row["arguments"]).iter().map(|value| text(value).to_owned()).collect::<Vec<_>>();
        for platform in ["darwin", "linux", "win32"] {
            assert_eq!(admitted_here(&registry, uv, "uv", &args, platform, true), row["lightExempt"] == true, "{platform}: {args:?}");
            assert!(!admitted_here(&registry, uv, "uv", &args, platform, false), "{platform}: {args:?}");
        }
    }
}
