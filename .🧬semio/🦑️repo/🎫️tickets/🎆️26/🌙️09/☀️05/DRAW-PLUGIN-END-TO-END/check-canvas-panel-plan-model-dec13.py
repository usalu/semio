from pathlib import Path
import json
import sqlite3
import subprocess

root = Path(__file__).resolve().parent
cases = json.loads((root / "canvas-panel-plan-cases-dec13.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases(visible integer, document integer, reconciled integer, owner integer, leaf integer, width real, height real, credit integer)")
db.executemany("insert into cases values (:visible,:document,:reconciled,:owner,:leaf,:width,:height,:credit)", cases)
oracle = [str(row[0]) for row in db.execute("select visible and document and reconciled and owner = leaf and width > 0 and height > 0 and credit > 0 from cases")]
assert oracle == [str(int(c["accept"])) for c in cases]
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
module = root / "canvas-panel-plan-model-dec13.rs"
lines = [f'#[path = {json.dumps(str(module), ensure_ascii=False)}] mod model;', 'use model::*;', 'fn main() {', 'assert!(PanelIssuer::new(0).is_none()); let mut issuer = PanelIssuer::new(11).unwrap();']
for i, case in enumerate(cases):
    b = lambda key: str(case[key]).lower()
    entry = 'PanelEntry::Mobile' if i == 1 else 'PanelEntry::Desktop(1)'
    lines += [f'let facts = PanelFacts {{ freshness: [1,2], entry: {entry}, owner: {case["owner"]}, selected_leaf: {case["leaf"]}, content: [0f32.to_bits(),0f32.to_bits(),({case["width"]}f32).to_bits(),({case["height"]}f32).to_bits()], visible: {b("visible")}, document_exists: {b("document")}, selection_reconciled: {b("reconciled")} }};', f'let mut credit = {case["credit"]};', 'let result = issuer.issue(facts, &mut credit);', 'println!("{}", u8::from(result.is_some()));', 'if let Some(plan) = result { assert!(plan.current(facts)); let mut changed = facts; changed.freshness[1] += 1; assert!(!plan.current(changed)); changed = facts; changed.content[0] = 1f32.to_bits(); assert!(!plan.current(changed)); assert_eq!(plan.content(), facts.content); }']
lines += ['}']
source = generated / 'canvas-panel-plan-model-harness.rs'
binary = generated / 'canvas-panel-plan-model-harness'
source.write_text("\n".join(lines))
subprocess.run(['rustc', '--edition=2021', str(source), '-o', str(binary)], check=True)
actual = subprocess.check_output([str(binary)], text=True).splitlines()
assert actual == oracle, (actual, oracle)
print(f'{len(cases)} Rust model cases matched SQLite; freshness and geometry changes rejected')
