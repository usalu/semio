"""🧪 Run the staged cursor against the live XML data declarations and cold path lowering."""

import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
schema = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema")
case = json.loads((ticket / "xml-path-diff-cases.json").read_bytes())
cursor = (ticket / "xml-path-diff-cursor.rs").read_text()
snapshot = (schema / "📸️snapshot/🦀️.rs").read_text()
diff = (schema / "🔺️diff/🦀️.rs").read_text()


def declaration(source, name):
    """🔎 Read the exact current data shape, excluding repository derive macros."""
    pattern = rf"^pub (?:struct|enum) {name} {{\n.*?^}}"
    match = re.findall(pattern, source, flags=re.MULTILINE | re.DOTALL)
    assert len(match) == 1, name
    body = re.sub(r"^\s*#\[(?!default\]).*\n", "", match[0], flags=re.MULTILINE)
    derive = "Clone, Debug, PartialEq"
    if name in {"XmlDiff", "XmlQuote"}:
        derive += ", Default"
    return f"#[derive({derive})]\n{body}"


model = [declaration(snapshot, name) for name in (
    "XmlAttr", "XmlNode", "XmlDoctype", "XmlExternalId",
    "XmlDtdDeclaration", "XmlQuote", "XmlDeclaration",
)]
model += [declaration(diff, name) for name in (
    "XmlDiff", "XmlNodeDiff", "XmlElementDiff", "XmlAttributesDiff",
    "XmlAttrModified", "XmlAttrAdded", "XmlChildrenDiff", "XmlChildModified", "XmlChildAdded",
)]
cold = re.findall(r"^pub fn diff_at_path\(.*?^}", diff, flags=re.MULTILINE | re.DOTALL)
assert len(cold) == 1

oracle = """
const { XMLParser } = require("fast-xml-parser");
const fs = require("node:fs");
const fixture = JSON.parse(fs.readFileSync(process.argv[1]));
const parser = new XMLParser({ preserveOrder: true });
function element(objects, index) {
  const elements = objects.filter(o => !Object.keys(o)[0].startsWith("#"));
  const value = elements[index];
  const name = Object.keys(value)[0];
  return [name, value[name]];
}
for (const item of fixture.paths) {
  let [name, children] = element(parser.parse(fixture.xml), 0);
  for (const index of item.path) [name, children] = element(children, index);
  if (name !== item.tag) throw Error(JSON.stringify({ item, name }));
}
console.log("fast-xml-parser matched all addressed element names");
"""
subprocess.run(
    ["repo", "tools", "exec", "--light", "node", "--", "-e", oracle, str(ticket / "xml-path-diff-cases.json")],
    check=True, timeout=30,
)

cases = ",\n".join(f"(&{item['path']}, {json.dumps(item['tag'])})" for item in case["paths"])
law = r"""
#[test]
fn construction_matches_cold_and_every_prefix_can_retire() {
    let cases: &[(&[usize], &str)] = &[__CASES__];
    for &(path, tag) in cases {
        let leaf = XmlNodeDiff::Text { text: Some(tag.into()) };
        let mut complete = XmlPathDiffCursor::new(path, leaf.clone());
        for _ in path {
            assert!(complete.needs_slot());
            let slot = Vec::with_capacity(2);
            let backing = slot.as_ptr();
            let slot = complete.advance(0, slot).unwrap();
            assert_eq!(slot.as_ptr(), backing);
            assert!(complete.advance(1, Vec::new()).is_err());
            assert_eq!(complete.advance(1, slot).unwrap().capacity(), 0);
        }
        assert!(!complete.needs_slot());
        assert_eq!(complete.finish().ok().unwrap(), diff_at_path(path, leaf.clone()));
        for prefix in 0..=path.len() {
            let mut closed = XmlPathDiffCursor::new(path, leaf.clone());
            let mut slots = Vec::new();
            for _ in 0..prefix {
                let slot = Vec::with_capacity(1);
                slots.push(slot.as_ptr());
                closed.advance(1, slot).unwrap();
            }
            closed.begin_close();
            assert!(!closed.needs_slot());
            assert!(closed.advance(1, Vec::with_capacity(1)).is_err());
            assert!(closed.release_one(0).is_none());
            while let Some(backing) = slots.pop() {
                assert!(closed.take_closed_leaf().is_none());
                let retired = closed.release_one(1).unwrap();
                assert!(retired.is_empty());
                assert_eq!(retired.as_ptr(), backing);
            }
            assert!(closed.release_one(1).is_none());
            assert_eq!(closed.take_closed_leaf(), Some(leaf.clone()));
            assert!(closed.take_closed_leaf().is_none());
        }
    }
}
""".replace("__CASES__", cases)
rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="xml-path-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n\n".join([*model, *cold, cursor, law]), encoding="utf-8")
    executable = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2021", "--test", str(source), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable), "--nocapture"], check=True, timeout=10)
