# Carves the pure XML plan helpers of the SpreadsheetML mutation plans into their own crate (one-shot).
import os, re, subprocess, sys, textwrap
base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations"
edit = base + "/🧭️canonical-edit"
donor = base + "/📦️packages/🦀️rust"
crate = edit + "/📦️packages/🦀️rust"
name = "semio-s-artifact-stdio-xlsx-base-plan-support"
ident = name.replace("-", "_")

def read(p):
    return open(p, encoding="utf-8").read()

def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)

def once(s, old, new):
    assert s.count(old) == 1, (old, s.count(old))
    return s.replace(old, new)

def cut(s, start, end):
    a = s.index(start)
    b = s.index(end, a)
    return s[:a] + s[b:], s[a:b]

p = edit + "/🦀️.rs"
s = read(p)
head = "// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9\n"
s, outside = cut(s, "mod outside_array {\n", "use outside_array::outside_array_matches;\n")
s = once(s, "use outside_array::outside_array_matches;\n", "")
s, leaves = cut(s, "//#region 🔖️DiffHelpers\n", "//#endregion 🔖️DiffHelpers")
s = once(s, "//#endregion 🔖️DiffHelpers\n\n", "")
s, texts = cut(s, head + "fn replace_text_contributions(", "/// 🧩️ The `si` element a fresh shared string holding")
s, fresh = cut(s, "/// 🧩️ The `si` element a fresh shared string holding", "/// ➕️ Inserts a shared string (`node`")
s = once(s, "mod numeric_batch;\n", f"""mod numeric_batch;

use {ident}::{{attribute_leaf, children_leaf, new_shared_string, node_at_mut, outside_array_matches, part_diff, replace_text_contributions}};
pub(super) use {ident}::modified_parts;
""")
s = once(s, "pub(super) mod dynamic_array_metadata;", f"pub(super) use {ident}::dynamic_array_metadata;") if "pub(super) mod dynamic_array_metadata;" in s else s
s = re.sub(r'#\[path = "dynamic-array-metadata\.rs"\]\n', "", s)
write(p, s)

body = outside[len("mod outside_array {\n"):outside.rindex("}\n")]
body = textwrap.dedent(body)
body = once(body, "use super::*;\n", """use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetAxis, column_letter, positioned_worksheet_children};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
""")
body = once(body, "pub(super) fn outside_array_matches", "pub fn outside_array_matches")
write(edit + "/🧮️outside-array/🦀️.rs", body)

blocks = leaves.replace("//#region 🔖️DiffHelpers\n", "") + texts + fresh
blocks = blocks.replace(head, "")
blocks = blocks.replace("pub(super) fn modified_parts", "pub fn modified_parts")
for fn, doc in (("children_leaf", "🌿️ The element diff that edits an element's children."), ("node_at_mut", "📍️ The node a physical path names."), ("replace_text_contributions", "🔤️ Replaces the text an entry contributes, keeping its runs.")):
    blocks = re.sub(r"(^|\n)fn %s\b" % fn, lambda m: "%s/// %s\nfn %s" % (m.group(1), doc, fn), blocks)
blocks = re.sub(r"(?m)^fn ", "pub fn ", blocks)
write(edit + "/🌿️xml-leaves/🦀️.rs", """//! 🌿️ Pure XML diff leaves of the SpreadsheetML mutation plans.

use super::*;

""" + blocks.strip() + "\n")

donor_toml = read(donor + "/Cargo.toml")
deps = ["semio-framework-pack-json", "semio-framework-value", "semio-os-kernel", "semio-framework-value-derive", "semio-s-artifact-stdio-contract", "semio-s-artifact-stdio-xml", "semio-s-artifact-stdio-zip", "semio-s-artifact-stdio-xlsx-base-model", "semio-s-artifact-stdio-xlsx-base-inferences"]
def dep(n):
    line = re.search(r"^%s = (.*)$" % re.escape(n), donor_toml, re.M).group(1)
    m = re.search(r'path = "([^"]+)"', line)
    return "%s = %s" % (n, line if not m else '{ path = "%s" }' % os.path.relpath(os.path.join(donor, m.group(1)), crate))
write(crate + "/Cargo.toml", f'''[package]
workspace = "{os.path.relpath(".", crate)}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🌿️ Pure XML plan helpers of the SpreadsheetML mutations."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
''' + "\n".join(dep(n) for n in deps) + "\n")
write(crate + "/🦀️.rs", '''//! 🌿️ Pure XML plan helpers of the SpreadsheetML mutations: diff leaves, the outside-array comparison and dynamic-array metadata.

extern crate semio_framework_value_derive as value_derive;
extern crate semio_os_kernel as protocol;

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use semio_s_artifact_stdio_xml::schema::diff::{XmlAttrModified, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff, diff_at_path};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use xlsx_inferences::cell_nodes::text_element;
use xlsx_inferences::inventory::{SharedStrings, qualified_like};
use xlsx_model::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};
use xlsx_model::vocabulary::{element_matches, encode_cell_text, namespace_scope};

#[path = "../../🌿️xml-leaves/🦀️.rs"]
mod xml_leaves;
pub use xml_leaves::*;
#[path = "../../🧮️outside-array/🦀️.rs"]
mod outside_array;
pub use outside_array::outside_array_matches;
#[path = "../../dynamic-array-metadata.rs"]
pub mod dynamic_array_metadata;
''')

p = edit + "/dynamic-array-metadata.rs"
s = read(p)
header = read(edit + "/🦀️.rs")
s = once(s, "use super::*;\n", """use super::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSnapshot, XlsxXmlPart};
use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode, fresh_relationship_id, resolve_relationship_target};
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta, OpcContentTypeRow, OpcContentTypesDiff, OpcDiff, OpcOwnerModification, OpcOwnerPatch, OpcOwnersDelta, OpcRelationshipsDelta};
use xlsx_inferences::inventory::{part_root, workbook_path, workbook_sheets};
use xlsx_model::diff::{XlsxXmlPartInsertion, XlsxXmlPartRemoval};
use xlsx_model::vocabulary::{SML_NS, SML_NS_STRICT, attribute_value};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument;

const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
""")
s = s.replace("pub(crate) fn ", "pub fn ")
write(p, s)

p = donor + "/Cargo.toml"
s = once(donor_toml, "[dependencies]\n", '[dependencies]\n%s = { path = "%s" }\n' % (name, os.path.relpath(crate, donor)))
write(p, s)
subprocess.run([sys.executable, "/private/tmp/claude-501/s/630596217740/scratchpad/lp-owner.py", "semio-s-artifact-stdio-xlsx-base-vocabulary", name, crate], check=True)
