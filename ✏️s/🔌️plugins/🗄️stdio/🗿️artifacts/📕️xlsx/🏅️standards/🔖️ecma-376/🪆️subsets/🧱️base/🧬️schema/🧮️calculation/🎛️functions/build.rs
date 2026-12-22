//! 🔧️ Compiles the neutral worksheet function registry into a static lookup table.
use serde_json::Value;
use std::{env, fs, path::PathBuf};

const FLAGS: [&str; 3] = ["dependencies", "stableCache", "arrayFormula"];

fn main() {
    println!("cargo:rerun-if-changed=../../🎛️functions/🔣️.json");
    let source = include_str!("🔣️.json");
    let registry: Value = serde_json::from_str(source).expect("worksheet function registry JSON");
    let mut entries: Vec<_> = registry.as_object().expect("worksheet function registry object").iter().collect();
    entries.sort_unstable_by_key(|(name, _)| *name);
    assert!(!entries.is_empty());
    let mut output = String::from("const FUNCTIONS: &[WorksheetFunction] = &[\n");
    for (name, flags) in entries {
        assert!(name.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            && name.split('.').all(|part| !part.is_empty() && part.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())));
        let flags = flags.as_array().expect("worksheet function capabilities");
        assert!(flags.iter().all(|flag| flag.as_str().is_some_and(|flag| FLAGS.contains(&flag))));
        let has = |flag| flags.iter().any(|entry| entry.as_str() == Some(flag));
        assert_eq!(flags.len(), FLAGS.into_iter().filter(|flag| has(flag)).count());
        output += &format!(
            "    WorksheetFunction {{ name: {name:?}, dependencies: {}, stable_cache: {}, array_formula: {} }},\n",
            has("dependencies"), has("stableCache"), has("arrayFormula"),
        );
    }
    output += "];\n";
    let output_directory = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output"));
    fs::write(output_directory.join("worksheet_functions.rs"), output).expect("generated worksheet function table");
    fs::write(output_directory.join("worksheet_units.rs"), compile_units()).expect("generated worksheet unit table");
}

fn compile_units() -> String {
    use std::fmt::Write;

    println!("cargo:rerun-if-changed=../../⚙️engineering/units.json");
    let source: Value = serde_json::from_str(include_str!("../⚙️engineering/units.json")).expect("worksheet units JSON");
    let mut units: Vec<_> = source["units"].as_object().expect("worksheet units").iter().collect();
    units.sort_unstable_by_key(|(name, _)| *name);
    let mut output = String::from("const UNITS: &[(&str, Unit)] = &[
");
    for (name, unit) in units {
        let dimension = unit["dimension"].as_str().expect("unit dimension");
        let scale = unit["scale"].as_f64().filter(|value| *value > 0.0).expect("unit scale");
        let origin = unit.get("origin").map_or(0.0, |value| value.as_f64().expect("unit origin"));
        let power = unit["prefixPower"].as_i64().filter(|value| (0..=3).contains(value)).expect("unit prefix power");
        writeln!(output, "    ({name:?}, Unit {{ dimension: {dimension:?}, scale: {scale:?}, origin: {origin:?}, prefix_power: {power} }}),").unwrap();
    }
    output.push_str("];
const PREFIXES: &[(&str, f64, bool)] = &[
");
    let mut prefixes: Vec<_> = source["prefixes"].as_object().expect("worksheet prefixes").iter().collect();
    prefixes.sort_unstable_by(|(left, _), (right, _)| right.len().cmp(&left.len()).then_with(|| left.cmp(right)));
    for (name, prefix) in prefixes {
        let scale = prefix["scale"].as_f64().filter(|value| *value > 0.0).expect("prefix scale");
        let binary = prefix["binary"].as_bool().expect("binary prefix flag");
        writeln!(output, "    ({name:?}, {scale:?}, {binary}),").unwrap();
    }
    output.push_str("];
");
    output
}
