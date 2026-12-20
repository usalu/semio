//! 🧮 Compile the build-policy patterns to byte transition tables for the native argument planner.

#[path = "../../🏗️build-surface/📋️coverage/🦀️.rs"]
mod coverage;
use coverage::missing;
#[path = "../../🏗️build-surface/📋️coverage/documents.rs"]
mod documents;
use regex_automata::{dfa::{dense, Automaton}, util::syntax, Input};
use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, path::PathBuf};

use semio_framework_repo_build_catalogue::JSON as CATALOGUE;
const POLICY: &str = include_str!("../../🖼️assets/🏗️build-surface.json");

fn table(pattern: &str) -> String {
    let dfa = dense::Builder::new().syntax(syntax::Config::new().unicode(false).utf8(false))
        .build(&format!(r"\A(?:{pattern})\z")).expect("compile build argument pattern");
    let classes: Vec<u8> = (0..=255).map(|byte| dfa.byte_classes().get(byte)).collect();
    let width = usize::from(*classes.iter().max().unwrap()) + 1;
    let representatives: Vec<u8> = (0..width).map(|class| classes.iter().position(|&id| usize::from(id) == class).unwrap() as u8).collect();
    let start = dfa.start_state_forward(&Input::new(b"")).unwrap();
    let mut ids = BTreeMap::from([(start, 0u16)]);
    let mut states = vec![start];
    let mut transitions = Vec::new();
    let mut accepting = Vec::new();
    let mut index = 0;
    while let Some(&state) = states.get(index) {
        accepting.push(dfa.is_match_state(dfa.next_eoi_state(state)));
        for &byte in &representatives {
            let next = dfa.next_state(state, byte);
            let id = ids.entry(next).or_insert_with(|| {
                let id = u16::try_from(states.len()).expect("argument pattern exceeds 65536 states");
                states.push(next);
                id
            });
            transitions.push(*id);
        }
        index += 1;
    }
    format!("Pattern{{classes:&[{}],width:{width},transitions:&[{}],accepting:&[{}]}}", compact(&classes), compact(&transitions), compact(&accepting))
}

/// 🗜️ Joins table values without spaces, so the generated pattern source stays small.
fn compact<T: ToString>(values: &[T]) -> String {
    values.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

fn main() {
    println!("cargo:rerun-if-changed=../../🖼️assets/🏗️build-surface.json");
    let policy: serde_json::Value = serde_json::from_str(POLICY).expect("read build surface");
    let mut patterns = BTreeSet::from([policy["identity"]["pattern"].as_str().expect("agent pattern")]);
    for tool in policy["tools"].as_array().expect("policy tools") {
        for input in tool["positional"].as_array().into_iter().flatten() {
            if let Some(pattern) = input["pattern"].as_str() { patterns.insert(pattern); }
        }
    }
    for name in ["wordPattern", "namePattern"] {
        if let Some(pattern) = policy["fleet"][name].as_str() { patterns.insert(pattern); }
    }
    for control in policy["fleet"]["controls"].as_array().into_iter().flatten() {
        if let Some(pattern) = control["pattern"].as_str() { patterns.insert(pattern); }
    }
    let catalogue: serde_json::Value = serde_json::from_str(CATALOGUE).expect("remote operation declarations");
    let missing = documents::missing_in_documents(&catalogue, &policy);
    assert!(missing.is_empty(), "catalogue rows neither exposed nor excluded: {}", missing.join(", "));
    for operation in catalogue["operations"].as_array().into_iter().flatten() {
        for row in std::iter::once(operation).chain(operation["subcommands"].as_array().into_iter().flatten()) {
            for arg in row["remote"]["arguments"].as_array().into_iter().flatten() {
                if let Some(pattern) = arg["pattern"].as_str() { patterns.insert(pattern); }
            }
        }
    }
    let mut source = String::from("match pattern {\n");
    for pattern in patterns { source.push_str(&format!("{pattern:?}=>Some(&{}),\n", table(pattern))); }
    source.push_str("_ => None,\n}");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(out.join("build-patterns.rs"), source).expect("write native build argument patterns");
}
