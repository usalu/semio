import sys, re
sys.path.insert(0, ".")
from carve_lib import *

GM = ROOT + "/✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap"
A = "🏅️standards/🔖️1/🪆️subsets/✳️any"
PACK = f"{GM}/{A}/🚪️io/💾️binary/📸️snapshot/📦️pack"
REC = f"{PACK}/🗃️records"
NAME = "semio-s-artifact-gis-gismap-snapshot-records"
SNAP = "semio-s-artifact-gis-gismap-snapshot"

p = f"{PACK}/🦀️.rs"
s = read(p)
lines = s.split("\n")
start = next(i for i, l in enumerate(lines) if l.startswith("#[derive(semio_framework_dsl_record_derive::DslRecord)]struct Child"))
end = next(i for i, l in enumerate(lines) if l.startswith("#[derive(semio_framework_dsl_record_derive::DslRecord)]#[dsl(extension=\"gismap\")]pub struct Map"))
moved = lines[start:end + 1]
tail_impl = next(i for i, l in enumerate(lines) if l.startswith("impl semio_framework_dsl_record::BorrowedDslField for Octets"))
moved_tail = lines[tail_impl]
rest = lines[:start] + ["pub use semio_s_artifact_gis_gismap_snapshot_records::{Map,Octets};", "use semio_s_artifact_gis_gismap_snapshot_records::{Child,Feature,Kind,Member,Value};"] + lines[end + 1:tail_impl] + lines[tail_impl + 1:]
s2 = "\n".join(rest)
old_head = "impl Map{\n pub fn from_snapshot(snapshot:&GisMapSnapshot)->Self{"
assert old_head in s2
s2 = s2.replace(old_head, "pub fn map_from_snapshot(snapshot:&GisMapSnapshot)->Map{", 1)
old_tail = "value:child(&snapshot.value),values}}\n}\n"
assert old_tail in s2
s2 = s2.replace(old_tail, "value:child(&snapshot.value),values}\n}\n", 1)
assert s2.count("Self{positions,routes,regions,drawing:child(&snapshot.drawing)") == 1
s2 = s2.replace("Self{positions,routes,regions,drawing:child(&snapshot.drawing)", "Map{positions,routes,regions,drawing:child(&snapshot.drawing)", 1)
assert "Map::from_snapshot(self)" in s2
s2 = s2.replace("Map::from_snapshot(self)", "map_from_snapshot(self)")
write(p, s2)

tp = f"{GM}/{A}/🚪️io/📝️text/📸️snapshot/🦀️.rs"
t = read(tp)
assert "Map::from_snapshot(self)" in t
write(tp, t.replace("Map::from_snapshot(self)", "map_from_snapshot(self)"))

body = "\n".join(moved)
body = body.replace("struct Child{", "pub struct Child{").replace("enum Kind{", "pub enum Kind{").replace("struct Member{", "pub struct Member{").replace("]struct Value{", "]pub struct Value{").replace("]struct Feature{", "]pub struct Feature{")
def pubfields(m):
    return m.group(1) + re.sub(r"(?<![A-Za-z_:])([a-z_]+):", r"pub \1:", m.group(2)) + "}"
body = re.sub(r"(pub struct (?:Child|Member|Value|Feature|Map)\{)([^}]*)\}", pubfields, body)
body = body.replace("pub struct Octets(semio_framework_dsl_record::RecordBytes);", "pub struct Octets(pub semio_framework_dsl_record::RecordBytes);")
write(f"{REC}/🦀️.rs", f"//! 🗃️ The literal flat native GIS map records: the record layer of the native Pack, SQLite and DSL text projections, derived once here so the snapshot crate only converts to and from them.\n\nuse semio_framework_dsl_record::DslField;\nuse semio_framework_value::ValueError;\n\n{body}\n{moved_tail}\n")

snap_m = read(f"{GM}/{A}/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml")
def dep(name):
    m = re.search(rf'^{re.escape(name)} = .*$', snap_m, re.M).group(0)
    return re.sub(r'path = "((?:\.\./)+)', lambda x: 'path = "' + "../" * (x.group(1).count("../") + 3), m)
deps = "\n".join(dep(n) for n in ["semio-framework-dsl-record", "semio-framework-dsl-record-derive", "semio-framework-value", "semio-framework-value-native-owned"])
write(f"{REC}/📦️packages/🦀️rust/Cargo.toml", f'''[package]
workspace = "../../../../../../../../../../.."
name = "{NAME}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Component crate of semio-s-artifact-gis-gismap: native flat records"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
{deps}
''')

sp = f"{GM}/{A}/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"
write(sp, snap_m.replace("[dependencies]\n", f'[dependencies]\n{NAME} = {{ path = "../../../../🚪️io/💾️binary/📸️snapshot/📦️pack/🗃️records/📦️packages/🦀️rust" }}\n', 1))

wp = GM + "/Cargo.toml"
w = read(wp)
anchor = f'    "{A}/🧬️schema/📸️snapshot/📦️packages/🦀️rust",\n'
assert anchor in w
write(wp, w.replace(anchor, anchor + f'    "{A}/🚪️io/💾️binary/📸️snapshot/📦️pack/🗃️records/📦️packages/🦀️rust",\n', 1))

recdeps = ["semio-framework-dsl-record", "semio-framework-dsl-record-derive", "semio-framework-value", "semio-framework-value-native-owned"]
for lp in ["🧑‍💻dev/🧹️fixture-sweep", "🧑‍💻dev/🎭️variants/🌍️gis/💡️services", "🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap", "🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain", "🔌️plugins/🌍️gis/🏭️bridge"]:
    f = f"{ROOT}/✏️s/{lp}/Cargo.lock"
    lock_apply(f, add={NAME: recdeps}, set_deps={SNAP: lock_deps(f, SNAP) + [NAME]})
f = HUB + "/Cargo.lock"
lock_apply(f, add={NAME: recdeps}, set_deps={SNAP: lock_deps(f, SNAP) + [NAME]})
owners_apply(add=[(NAME, f"✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/{A}/🚪️io/💾️binary/📸️snapshot/📦️pack/🗃️records/📦️packages/🦀️rust")])
print("ok")
