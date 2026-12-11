"""🧾️ Cross-check the live recorded n50 result with independent SQLite."""

import csv
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
artifact = next(workspace.glob("✏️s/🔌️plugins/📕️norm/*/🧱️din4108/🏅*/🔖*/🪆*/✳*"))
module = artifact / "🧬️schema/💡️inferences/⚖️checks/🌬️part-7/🦀️.rs"
fixture = artifact / "🧬️schema/🧪️tests/⚖️compliance/📋️recorded-airtightness.tsv"
rule = module.read_text().split("pub fn record_airtightness", 1)[1].split("// #endregion", 1)[0]
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = generated / "din4108-recorded-airtightness.rs"
binary = source.with_suffix(".exe")
source.write_text(r'''
struct SubjectRef;
impl SubjectRef { fn new(_: &str, path: &str, _: [&str; 2]) -> Self { assert_eq!(path, "airtightnessN50"); Self } }
struct ClauseId;
impl ClauseId { fn new(_: &str, part: &str, _: &str) -> Self { assert_eq!(part, "§5"); Self } }
enum AnnexChoice { De }
enum QuantityKind { VentilationRate }
struct Quantity(f64);
impl Quantity { fn new(_: QuantityKind, value: f64) -> Self { Self(value) } }
enum CheckStatus { UnverifiedBasis }
pub struct CheckResult { value: Option<f64>, unverified: bool }
impl CheckResult {
    fn assess(id: &str, edition: &str, _: ClauseId, _: SubjectRef, _: [&str; 2]) -> Self {
        assert_eq!(id, "din4108-7.n50"); assert_eq!(edition, "DIN 4108-7:2026-04");
        Self { value: None, unverified: false }
    }
    fn annex(self, _: AnnexChoice) -> Self { self }
    fn informative(mut self, quantity: Quantity) -> Self { self.value = Some(quantity.0); self }
    fn status(mut self, _: CheckStatus) -> Self { self.unverified = true; self }
    fn explanation(self, words: [&str; 2]) -> Self { assert!(!words[0].is_empty() && words[0] != words[1]); self }
    fn build(self) -> Self { self }
}
fn loc<'a>(en: &'a str, de: &'a str) -> [&'a str; 2] { [en, de] }
pub fn record_airtightness''' + rule + r'''
fn main() {
    for case in std::env::args().skip(1) {
        let value: f64 = case.parse().unwrap();
        let result = record_airtightness(value);
        assert!(result.unverified);
        if let Some(recorded) = result.value { assert_eq!(value, recorded); }
        println!("{}", result.value.is_some());
    }
}
''', encoding="utf-8")
subprocess.run(
    ["repo", "tools", "exec", "--light", "rustc", "--", "--edition", "2024",
     str(source), "-o", str(binary)], check=True, cwd=workspace,
)
with fixture.open(newline="", encoding="utf-8") as file:
    rows = list(csv.DictReader(file, delimiter="\t"))
actual = subprocess.check_output([binary, *(row["rate"] for row in rows)], text=True).splitlines()
with sqlite3.connect(":memory:") as db:
    for row, production in zip(rows, actual, strict=True):
        expected, = db.execute("SELECT coalesce(? BETWEEN 0.0 AND 1.7976931348623157e308, 0)", (float(row["rate"]),)).fetchone()
        assert (production == "true") == bool(expected) == (row["retained"] == "yes"), row["rate"]
print(f"DIN 4108 entered airtightness matched SQLite for {len(rows)} measurements.")
