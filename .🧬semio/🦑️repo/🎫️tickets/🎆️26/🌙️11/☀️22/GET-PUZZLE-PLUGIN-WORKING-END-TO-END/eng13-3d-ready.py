import hashlib, os, sys
sys.dont_write_bytecode = True
root = "/home/deck/semio"
w3 = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d"
m = w3 + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
pk = m + "/📦️packages/🦀️rust"
out = os.path.dirname(os.path.abspath(__file__)) + "/ready/engine-crates/3d"
def md5(p): return hashlib.md5(open(p, "rb").read()).hexdigest()
rs = open(m + "/🦀️.rs").read()
anchor = "//#endregion 🧪️Tests\n"
assert rs.count(anchor) == 1
tests_block = '//#region 🧪️Tests\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n\n#[cfg(test)]\n#[path = "🧪️tests/🔬️committed-fixtures/🦀️.rs"]\nmod committed_fixtures;\n//#endregion 🧪️Tests\n'
assert rs.count(tests_block) == 1
rs2 = rs.replace(tests_block, '//#region 🧳️Retained\n#[path = "🧳️retained/🦀️.rs"]\nmod retained;\npub use retained::Puzzle3dMutationPreparation;\n//#endregion 🧳️Retained\n')
old_attr = '#[cfg_attr(test, serde(tag = "mutation", rename_all = "camelCase"))]'
assert rs2.count(old_attr) == 1
rs2 = rs2.replace(old_attr, '#[cfg_attr(any(test, feature = "testing"), serde(tag = "mutation", rename_all = "camelCase"))]')
tm = open(pk + "/Cargo.toml").read()
dev_anchor = 'semio-os-command = { path = "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust" }\n\n[[test]]\nname = "scenes-object"'
assert tm.count(dev_anchor) == 1
cst = os.path.relpath(root + "/🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust", pk)
dev_add = 'semio-os-command = { path = "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust" }\nsemio-framework-value-clone-source-testing = { path = "' + cst + '" }\nsemio-framework-trace = { workspace = true }\n\n[[test]]\nname = "scenes-object"'
LIBN = "semio_s_artifact_puzzle_3d_mutations"
import re
def with_header(s, header):
    lines = s.split("\n"); i = 0
    while i < len(lines) and (lines[i].startswith("//!") or lines[i].startswith("#![") or lines[i] == ""): i += 1
    return "\n".join(lines[:i] + [header.rstrip("\n")] + lines[i:])
def conv(live, header):
    s = open(live).read()
    s = s.replace("use crate::io::binary::mutations::*;", "use " + LIBN + "::io::binary::mutations::*;\nuse " + LIBN + "::*;").replace("use crate as puzzle_3d;", "use " + LIBN + " as puzzle_3d;")
    s = s.replace("use super::*;", "use " + LIBN + "::*;").replace("use super::Puzzle3dMutation;", "use " + LIBN + "::Puzzle3dMutation;")
    s = re.sub(r"\bcrate::", LIBN + "::", s)
    return with_header(s, header)
tests = [("unit", m + "/🧪️tests/🔬️unit/🦀️.rs", "unit.🦀️.rs.new"), ("committed-fixtures", m + "/🧪️tests/🔬️committed-fixtures/🦀️.rs", "committed-fixtures.🦀️.rs.new")]
wf = w3 + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️wire-format-guard/🦀️.rs"
tests.append(("wire-format-guard", wf, "wire-format-guard.🦀️.rs.new"))
for tname, live, name in tests:
    hdr = "extern crate semio_os_kernel as protocol;\n" + ("use protocol::ColdMutation;\nuse semio_s_artifact_puzzle_3d_mutations_vortex::replace_attraction_geometry::mutation::ReplaceAttractionGeometry;\n" if tname == "unit" else "use semio_s_artifact_puzzle_3d_model::Puzzle3dEngineCommand;\n" if tname == "wire-format-guard" else "")
    body = conv(live, hdr)
    open(out + "/" + name, "w").write(body)
    open(out + "/" + name + ".base.md5", "w").write(md5(live) + "  " + live.replace(root + "/", "") + "\n")
fin = os.environ.get("FINAL3D", os.path.dirname(os.path.abspath(__file__)) + "/ready/m3d13-final2")
if os.path.exists(fin + "/🦀️.rs") and "retained_selection_index" in open(fin + "/🦀️.rs").read():
    sel = os.path.relpath(root + "/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust", pk)
    dev_add = dev_add.replace("[[test]]", "[[test]]")
    shared_line = 'semio-framework-replication-retained-selection-index = { path = "' + sel + '" }\n'
else:
    shared_line = ""
tm2 = tm.replace(dev_anchor, dev_add)
if shared_line:
    k = tm2.index("[dev-dependencies]")
    tm2 = tm2[:k] + shared_line + "\n" + tm2[k:] if False else tm2.replace("\n\n[features]", "\n" + shared_line.rstrip("\n") + "\n\n[features]", 1)
tm2 = tm2.rstrip("\n") + '\n\n[[test]]\nname = "retained-mutation"\nrequired-features = ["testing"]\npath = "../../🧳️retained/🧪️tests/🦀️.rs"\n'
for tname, rel in (("unit", "🧪️tests/🔬️unit/🦀️.rs"), ("committed-fixtures", "🧪️tests/🔬️committed-fixtures/🦀️.rs"), ("wire-format-guard", "ABS")):
    tm2 += '\n[[test]]\nname = "%s"\nrequired-features = ["testing"]\npath = "%s"\n' % (tname, os.path.relpath(w3 + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️wire-format-guard/🦀️.rs" if rel == "ABS" else m + "/" + rel, pk))
iob = w3 + "/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs"
ios = open(iob).read()
blk = '//#region 🔒️WireFormatGuard\n#[cfg(test)]\n#[path = "🧪️tests/🔬️wire-format-guard/🦀️.rs"]\nmod wire_format_guard;\n//#endregion 🔒️WireFormatGuard\n'
assert ios.count(blk) == 1
open(out + "/io-binary.🦀️.rs.new", "w").write(ios.replace(blk, ""))
open(out + "/io-binary.🦀️.rs.new.base.md5", "w").write(md5(iob) + "  " + iob.replace(root + "/", "") + "\n")
for name, body, live in [("🦀️.rs.new", rs2, m + "/🦀️.rs"), ("Cargo.toml.new", tm2, pk + "/Cargo.toml")]:
    open(out + "/" + name, "w").write(body)
    open(out + "/" + name + ".base.md5", "w").write(md5(live) + "  " + live.replace(root + "/", "") + "\n")
print(cst)
