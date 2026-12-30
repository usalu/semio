from pathlib import Path
import hashlib
import json
import sqlite3
import tomllib

law = json.loads(Path(__file__).with_name("din4108-trace-ownership.json").read_text())
workspace = Path(law["workspace"])
member = workspace / law["member"]
manifest = member / "Cargo.toml"
workspace_config = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]
source = Path(law["source"])
catalogue = Path(law["catalogue"]).read_text()
assert hashlib.sha256(source.read_bytes()).hexdigest() == law["sourceDigest"]
assert law["member"] in workspace_config["members"]
assert workspace_config["dependencies"][law["package"]]["path"] == law["member"]
owner = tomllib.loads(manifest.read_text())
assert owner["package"]["name"] == law["package"]
assert (member / owner["lib"]["path"]).resolve() == source.resolve()
assert owner["dependencies"] == {"semio-s-plugin-norm-compliance": {"workspace": True}}
editor = tomllib.loads((workspace / law["editorMember"] / "Cargo.toml").read_text())
assert editor["package"]["name"] == law["editor"]
assert editor["dependencies"][law["package"]] == {"workspace": True}
db = sqlite3.connect(":memory:")
with source.with_name("🔣️.json").open() as stream:
    trace = json.load(stream)
assert db.execute(
    "SELECT json_array_length(?1, '$.items'), json_array_length(?1, '$.sections'), "
    "instr(?2, ?3) > 0, instr(?2, 'mod spec_trace;') = 0, "
    "instr(?2, 'spec_trace_section_tables(&SPEC_TRACE, SECTIONS)') > 0",
    (json.dumps(trace), catalogue, "use " + law["package"].replace("-", "_") + "::{SECTIONS, TABLE as SPEC_TRACE};"),
).fetchone() == (law["items"], law["sections"], 1, 1, 1)
for lock_file in law["lockfiles"]:
    packages = tomllib.loads(Path(lock_file).read_text())["package"]
    locked = [package for package in packages if package["name"] == law["package"]]
    assert len(locked) == 1 and locked[0]["dependencies"] == ["semio-s-plugin-norm-compliance"], lock_file
    editors = [package for package in packages if package["name"] == law["editor"]]
    assert len(editors) == 1 and editors[0]["dependencies"].count(law["package"]) == 1, lock_file
print(f"{law['package']}: {law['items']} unchanged trace items across {law['sections']} catalogue sections")
