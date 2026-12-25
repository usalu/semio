//! 🧾️ Every Layout mutation kind is named by every representation and applies and inverts on a committed witness.
use crate::LayoutMutation;
use super::*;
use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _, Mutation as _, SemanticMutation as _};

/// 🏷️ `delete-layer` as `DeleteLayer`.
fn pascal(kind: &str) -> String {
    kind.split('-').map(|word| word[..1].to_uppercase() + &word[1..]).collect()
}

/// 🔤️ Whole identifiers of one specification fragment.
fn identifiers(text: &str) -> std::collections::HashSet<&str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).collect()
}

/// 🔗️ Member names of the `LayoutMutation` union.
fn union(text: &str) -> std::collections::HashSet<&str> {
    identifiers(&text[text.find("union LayoutMutation").expect("union")..])
}

/// 🧫️ Every committed (name, base, mutation) witness of the shared corpora.
pub(crate) fn witnesses() -> Vec<(String, LayoutSnapshot, LayoutMutation)> {
    let mut rows = Vec::new();
    let decode = |name: String, before: &str, mutation: &str| {
        let (base, mutation) = text::bridge_decode_pair(before, mutation).unwrap_or_else(|error| panic!("{name}: {error}"));
        (name, base, mutation)
    };
    for corpus in ["🧬️structure", "🕸️graph", "⚙️semantic", "🧺️groups"] {
        let corpus: serde_json::Value = serde_json::from_str(&crate::test_fixture_text(&format!("../../../../🧪️tests/🧫️fixtures/{corpus}/🔣️.json"))).unwrap();
        for case in corpus["cases"].as_array().unwrap() {
            rows.push(decode(case["name"].as_str().unwrap().into(), &case["before"].to_string(), &case["mutation"].to_string()));
        }
    }
    let golden = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../🧪️tests/🧫️fixtures/🧬️mutations"));
    for leaf in std::fs::read_dir(golden).expect("the committed fixture tree").flatten() {
        for case in std::fs::read_dir(leaf.path()).expect("the leaf's cases").flatten() {
            let (Ok(before), Ok(mutation)) = (std::fs::read_to_string(case.path().join("📸️snapshot/⬅️before/🔣️.json")), std::fs::read_to_string(case.path().join("🦠️mutation/🔣️.json"))) else { continue };
            rows.push(decode(case.path().display().to_string(), &before, &mutation));
        }
    }
    rows
}

#[test]
fn every_kind_applies_and_is_undone_by_its_inverse() {
    let mut covered = std::collections::BTreeSet::new();
    for (name, base, mutation) in witnesses() {
        let outcome = mutation.diff(&base);
        let mut state = protocol::apply_diff_cold(outcome.diff(), &base).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        if state == base { continue; }
        for step in mutation.inverse(&base).expect("inverse").into_iter().rev() {
            state = protocol::apply_diff_cold(step.diff(&state).diff(), &state).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        }
        assert_eq!(state, base, "{name}: inverse restores the base");
        covered.insert(mutation.semantics().kind);
    }
    let missing: Vec<&&str> = KINDS.iter().filter(|kind| !covered.contains(**kind)).collect();
    assert!(missing.is_empty(), "kinds without a changing witness: {missing:?}");
}

#[test]
fn every_representation_names_every_kind() {
    let read = |path: &str| crate::test_fixture_text(path);
    let schema_graphql = read("../../🔗️.graphql");
    let schema_json = read("../../🔣️.json");
    let twin = read("../../🟦️.ts");
    let twin_kinds = read("../../⚙️evaluate/🟦️.ts");
    let protocol_spec = read("../../../../🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio");
    let grammar = read("../../../../🚪️io/📝️text/🧬️mutations/📖️.grammar.semio");
    let ebnf = read("../../../../🚪️io/📝️text/🧬️mutations/🔤️.ebnf");
    let antlr = read("../../../../🚪️io/📝️text/🧬️mutations/🅰️.g4");
    let text_json = read("../../../../🚪️io/📝️text/🧬️mutations/🔣️.json");
    let text_graphql = read("../../../../🚪️io/📝️text/🧬️mutations/🔗️.graphql");
    let proto = read("../../../../🚪️io/📝️text/🧬️mutations/🛰️.proto");
    let (schema_union, text_union) = (union(schema_graphql), union(text_graphql));
    let proto_oneof = identifiers(&proto[proto.find("message LayoutMutation").expect("oneof")..]);
    let antlr_line = identifiers(antlr.lines().find(|line| line.starts_with("line:")).expect("line rule"));
    let mut missing = Vec::new();
    for kind in KINDS {
        let name = pascal(kind);
        let camel = name[..1].to_lowercase() + &name[1..];
        let words = kind.replace('-', " ");
        for (representation, named) in [
            ("schema graphql", schema_union.contains(name.as_str()) && schema_graphql.contains(&format!("type {name} "))),
            ("schema json", schema_json.contains(&format!("/mutation/{kind}/schema.json"))),
            ("typescript union", twin.contains(&format!("| {{ {name}: {name} }}"))),
            ("typescript kinds", twin_kinds.contains(&format!("\"{name}\""))),
            ("binary protocol", protocol_spec.contains(&format!("record {kind} tag="))),
            ("semio grammar", grammar.contains(&format!("/ {kind}\n")) && grammar.contains(&format!("\n{kind} = \"{kind}\""))),
            ("ebnf", ebnf.contains(&format!("| {words}")) || ebnf.contains(&format!("line = {words}"))),
            ("ebnf rule", ebnf.contains(&format!("{words} = '{kind}'"))),
            ("antlr", antlr_line.contains(camel.as_str()) && antlr.contains(&format!("{camel}: '{kind}'"))),
            ("text json", text_json.contains(&format!("\"const\": \"{kind}\""))),
            ("text graphql", text_union.contains(name.as_str()) && text_graphql.contains(&format!("input {name} "))),
            ("proto", proto_oneof.contains(name.as_str()) && proto.contains(&format!("message {name} {{"))),
        ] {
            if !named { missing.push(format!("{representation}: {kind}")); }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
