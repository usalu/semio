//! 🧬️ Native twin of the TypeScript exporter: the versioned schema table renders the mirror in this language and must equal the mirror the TypeScript producer published from the same table.
//! @see ../🧬️schema/🔣️.json

use semio_ui_contract_typegen::TABLE;
use serde_json::Value;
use std::collections::HashSet;

const MIRROR: &str = include_str!("../../../../../🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts");

/// 🔍️ Rejects unversioned, duplicate, or name-mismatched schema rows before generation.
fn validate(table: &Value) -> Result<(), String> {
    let mut names = HashSet::new();
    for row in table["types"].as_array().ok_or("types missing")? {
        let name = row["name"].as_str().ok_or("name missing")?;
        if row["version"].as_u64().is_none_or(|version| version == 0) { return Err(format!("schema `{name}` has no positive version")); }
        if !names.insert(name) { return Err(format!("duplicate schema `{name}`")); }
        let text = row["typescript"].as_str().unwrap_or_default();
        if !text.contains(&format!("export type {name}")) && !text.contains(&format!("export interface {name}")) { return Err(format!("schema `{name}` declaration has a mismatched name")); }
    }
    Ok(())
}

/// 🟦️ Renders the stable language projection consumed by every semantic UI host.
fn render(table: &Value) -> String {
    let rows: Vec<&str> = table["types"].as_array().expect("types").iter().map(|row| row["typescript"].as_str().expect("typescript")).collect();
    format!("{}{}\n", table["header"].as_str().expect("header"), rows.join("\n\n"))
}

#[test]
fn exports_typescript_bindings() {
    let table: Value = serde_json::from_str(TABLE).unwrap();
    validate(&table).unwrap();
    assert_eq!(table["types"].as_array().unwrap().len(), 92);
    assert_eq!(render(&table), MIRROR);
}

#[test]
fn the_validation_refuses_unversioned_duplicate_and_mismatched_rows() {
    let row = |name: &str, version: u64, text: &str| serde_json::json!({"name": name, "version": version, "typescript": text});
    let table = |rows: Vec<Value>| serde_json::json!({"header": "", "types": rows});
    assert!(validate(&table(vec![row("A", 1, "export type A = 1;")])).is_ok());
    assert!(validate(&table(vec![row("A", 1, "export interface A {}")])).is_ok());
    assert!(validate(&table(vec![row("A", 0, "export type A = 1;")])).unwrap_err().contains("positive version"));
    assert!(validate(&table(vec![row("A", 1, "export type A = 1;"), row("A", 1, "export type A = 2;")])).unwrap_err().contains("duplicate"));
    assert!(validate(&table(vec![row("A", 1, "export type B = 1;")])).unwrap_err().contains("mismatched"));
}
