from pathlib import Path
import tomllib
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation")
m=root/"🧱️owner/📦️packages/🦀️rust/Cargo.toml"
v=tomllib.loads(m.read_text());row=next((x for x in v.get("test",[]) if x["name"]=="retirement-owner-laws"),None)
assert row is not None, "separate real retirement test target required"
wrapper=(m.parent/row["path"]).resolve();s=wrapper.read_text()
for segment in ("📃️mounted/🖼️view-retirement/🦀️.rs","📃️mounted/🖼️view-retirement/🧪️tests/🦀️.rs","🧪️incarnation-gate/🦀️.rs"):
 line=next(x for x in s.splitlines() if segment in x);target=(wrapper.parent/line.split(chr(34))[1]).resolve();assert target.is_file()
assert "🧪️incarnation-gate/🦀️.rs" not in (root/"🦀️.rs").read_text()
assert '🧪️tests/🦀️.rs' not in (root/"📃️mounted/🖼️view-retirement/🦀️.rs").read_text()
print("independent test target retains original implementation and both fixtures")
