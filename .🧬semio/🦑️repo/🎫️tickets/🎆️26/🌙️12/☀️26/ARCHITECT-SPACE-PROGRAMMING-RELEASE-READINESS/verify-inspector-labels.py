import json
import os
import sqlite3
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


EDITOR = Path("✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
INSPECTOR = EDITOR / "📌️panels/🔍️inspection"


def main():
    fixture = json.loads((INSPECTOR / "🧪️tests/🧫️fixtures/🔣️panels.json").read_text())["space"]
    connection = sqlite3.connect(":memory:")
    try:
        rows = connection.execute(
            "WITH terms(rank, en, de, value) AS (VALUES (1,'Minimum','Minimum',?), (2,'Target','Soll',?), (3,'Maximum','Maximum',?)) "
            "SELECT group_concat(en || ' ' || value || ' ' || ?, ' · '), "
            "group_concat(de || ' ' || replace(value, '.', ',') || ' ' || ?, ' · ') FROM (SELECT * FROM terms ORDER BY rank)",
            (fixture["minimum"], fixture["target"], fixture["maximum"], fixture["unit"], fixture["unit"]),
        ).fetchone()
    finally:
        connection.close()
    assert rows == (fixture["en"]["area"], fixture["de"]["area"])

    vocabulary = (EDITOR / "🧱️editor-vocabulary/🦀️.rs").read_text()
    kinds = vocabulary[vocabulary.index("pub fn element_kind_label("):vocabulary.index("/// 🧱️ Finalizes")]
    inspector = (INSPECTOR / "🦀️.rs").read_text()
    quantities = inspector[inspector.index("fn quantity_details("):inspector.index("fn render_space(")]
    source = f"""
#![allow(dead_code)]
mod semio_plugin {{
    #[derive(Clone, Copy)]
    pub enum Locale {{ En, De }}
    pub fn surface_name<'a>(locale: Locale, en: &'a str, de: &'a str) -> &'a str {{
        match locale {{ Locale::En => en, Locale::De => de }}
    }}
}}
use semio_plugin::{{Locale, surface_name}};
pub enum ProgramElementKind {{ Building, Campus, Floor, Zone, Room, Suite, Department, System, Circulation, Support, Outdoor, FurnitureGroup, Other }}
struct QuantitySpec {{ min: Option<f64>, max: Option<f64>, target: Option<f64>, unit: String }}
{kinds}
{quantities}
fn main() {{
    let area = QuantitySpec {{ min: Some({fixture["minimum"]}), target: Some({fixture["target"]}), max: Some({fixture["maximum"]}), unit: {json.dumps(fixture["unit"], ensure_ascii=False)}.into() }};
    assert_eq!(element_kind_label(&ProgramElementKind::Room, Locale::En), {json.dumps(fixture["en"]["kind"], ensure_ascii=False)});
    assert_eq!(element_kind_label(&ProgramElementKind::Room, Locale::De), {json.dumps(fixture["de"]["kind"], ensure_ascii=False)});
    assert_eq!(quantity_details(&area, Locale::En).as_deref(), Some({json.dumps(rows[0], ensure_ascii=False)}));
    assert_eq!(quantity_details(&area, Locale::De).as_deref(), Some({json.dumps(rows[1], ensure_ascii=False)}));
    let unbounded = QuantitySpec {{ min: None, max: None, target: Some(f64::NAN), unit: String::new() }};
    assert_eq!(quantity_details(&unbounded, Locale::En), None);
    let count = QuantitySpec {{ min: None, max: Some(5.0), target: None, unit: String::new() }};
    assert_eq!(quantity_details(&count, Locale::De).as_deref(), Some("Maximum 5"));
}}
"""
    generated = Path(__file__).parent / "🗑️generated"
    generated.mkdir(exist_ok=True)
    with TemporaryDirectory(prefix="i-", dir=generated) as scratch:
        path = Path(scratch)
        code = path / "inspector.rs"
        binary = path / ("inspector.exe" if os.name == "nt" else "inspector")
        code.write_text(source)
        subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc", "--edition", "2024", str(code), "-o", str(binary)], check=True)
        subprocess.run([binary], check=True)
    if not any(generated.iterdir()):
        generated.rmdir()
    print("Both Inspector locales agree with SQLite quantities and the neutral labels.")


if __name__ == "__main__":
    main()
