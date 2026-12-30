"""📦 Check worksheet-slot authority using a real package and the live Rust validator."""

import copy
import io
import json
import pathlib
import posixpath
import subprocess
import sys
import tempfile
import zipfile

from lxml import etree
import openpyxl

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1]).resolve()
mutations = base / "🧬️schema/🧬️mutations"
fixture = json.loads((mutations / "🧪️tests/🔬️unit/worksheet-slot-authority.json").read_text())
source = (mutations / "🧭️canonical-edit/🦀️.rs").read_text()
start = source.index("fn validate_sheet_slot(")
validator = source[start:source.index("/// ➕️ Inserts a sheet", start)]
sheet_id_source = json.dumps(str(base / "🧬️schema/🗣️vocabulary/sheet-id.rs"), ensure_ascii=False)

main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict = "http://purl.oclc.org/ooxml/officeDocument/relationships"
pkg = "http://schemas.openxmlformats.org/package/2006/content-types"
rid_attr = f"{{{rel}}}id"
workbook_path = "xl/workbook.xml"

workbook = openpyxl.Workbook()
workbook.active.title = "Original"
workbook.create_sheet("Authored")
output = io.BytesIO()
workbook.save(output)
with zipfile.ZipFile(io.BytesIO(output.getvalue())) as archive:
    owner = etree.fromstring(archive.read(workbook_path))
    existing, original_entry = owner.findall(f".//{{{main}}}sheet")
    relationships = etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    original_rel = next(item for item in relationships if item.get("Id") == original_entry.get(rid_attr))
    target = original_rel.get("Target")
    part_path = posixpath.normpath(target.lstrip("/") if target.startswith("/") else posixpath.join("xl", target))
    original_root = etree.fromstring(archive.read(part_path))
    types = etree.fromstring(archive.read("[Content_Types].xml"))
    original_type = next(item.get("ContentType") for item in types.findall(f"{{{pkg}}}Override") if item.get("PartName") == f"/{part_path}")

rust = lambda value: json.dumps(value, ensure_ascii=False)

def node(element):
    name = etree.QName(element)
    attrs = []
    for key, value in element.attrib.items():
        attr = etree.QName(key)
        attrs.append(f"({rust(attr.namespace or '')}.into(), {rust(attr.localname)}.into(), {rust(value)}.into())")
    return f"XmlNode {{ uri: {rust(name.namespace or '')}.into(), local: {rust(name.localname)}.into(), attrs: vec![{', '.join(attrs)}] }}"

rows = []
for case in fixture:
    entry, relationship, root = copy.deepcopy((original_entry, original_rel, original_root))
    content_type = original_type
    edit, value = case["edit"], case.get("value")
    if edit == "sheetId":
        entry.set("sheetId", value)
    elif edit == "dropRelationshipId":
        del entry.attrib[rid_attr]
    elif edit == "relationshipId":
        entry.set(rid_attr, value)
    elif edit == "external":
        relationship.set("TargetMode", "External")
    elif edit == "relationshipType":
        relationship.set("Type", value)
    elif edit == "target":
        relationship.set("Target", value)
    elif edit == "contentType":
        content_type = value
    elif edit == "partRoot":
        root = etree.fromstring(value.encode())
    elif edit != "none":
        raise AssertionError(case)

    raw_target = relationship.get("Target")
    resolved = posixpath.normpath(raw_target.lstrip("/") if raw_target.startswith("/") else posixpath.join("xl", raw_target))
    authored_id = int(entry.get("sheetId"))
    accepted = (
        entry.get("name") == "Authored"
        and 0 < authored_id <= (1 << 32) - 1
        and authored_id != int(existing.get("sheetId"))
        and entry.get(rid_attr) == relationship.get("Id")
        and relationship.get("TargetMode", "Internal") == "Internal"
        and resolved == part_path
        and relationship.get("Type") in {rel + "/worksheet", strict + "/worksheet"}
        and root.tag == f"{{{main}}}worksheet"
        and content_type == original_type
    )
    assert accepted == case["accepted"], case
    mode = relationship.get("TargetMode", "Internal")
    rows.append(
        f"assert_eq!(check({node(entry)}, {node(root)}, {rust(relationship.get('Id'))}, "
        f"{rust(relationship.get('Type'))}, {rust(raw_target)}, OpcTargetMode::{mode}, {rust(content_type)}), "
        f"{str(accepted).lower()}, {rust(case['name'])});"
    )

support = f"""
const R_NS: &str = {rust(rel)};
const R_NS_STRICT: &str = {rust(strict)};
const REL_TYPE_WORKSHEET: &str = {rust(rel + '/worksheet')};
const WORKSHEET_CONTENT_TYPE: &str = {rust(original_type)};
const WORKBOOK_PATH: &str = {rust(workbook_path)};
const PART_PATH: &str = {rust(part_path)};
const MAIN: &str = {rust(main)};
const OCCUPIED_SHEET_ID: u64 = {int(existing.get('sheetId'))};
#[path = {sheet_id_source}]
mod sheet_id;
""" + r"""
struct XmlNode { uri: String, local: String, attrs: Vec<(String, String, String)> }
struct Sheet { sheet_id: Option<u64> }
struct Sheets<'a> { scope: Vec<(String, String)>, namespace: String, workbook_path: String, entries: &'a [Sheet] }
#[derive(PartialEq, Eq)]
enum OpcTargetMode { Internal, External }
struct Relationship { id: String, rel_type: String, target: String, target_mode: OpcTargetMode }
struct Document { root: Option<XmlNode> }
mod insert_sheet {
    use super::*;
    pub(super) struct XlsxSheetSlot { pub relationship: Relationship, pub part_path: String, pub placement: Option<()>, pub content_type: String, pub document: Document }
}

fn namespace_scope(inherited: &[(String,String)], _: &XmlNode) -> Vec<(String,String)> { inherited.to_vec() }
fn element_matches(node: &XmlNode, _: &[(String,String)], namespaces: &[&str], local: &str) -> Result<bool, String> {
    Ok(node.local == local && namespaces.contains(&node.uri.as_str()))
}
fn attribute_value<'a>(node: &'a XmlNode, _: &[(String,String)], namespaces: &[&str], local: &str) -> Result<Option<&'a str>, String> {
    Ok(node.attrs.iter().find(|(uri, name, _)| name == local && namespaces.contains(&uri.as_str())).map(|(_, _, val)| val.as_str()))
}
fn resolve_relationship_target(owner: &str, target: &str) -> String {
    if target.starts_with('/') { return target.trim_start_matches('/').into(); }
    format!("{}/{target}", owner.rsplit_once('/').unwrap().0)
}
fn check(entry: XmlNode, root: XmlNode, id: &str, relation: &str, target: &str, mode: OpcTargetMode, content_type: &str) -> bool {
    let occupied = [Sheet { sheet_id: Some(OCCUPIED_SHEET_ID) }];
    let sheets = Sheets { scope: vec![], namespace: MAIN.into(), workbook_path: WORKBOOK_PATH.into(), entries: &occupied };
    let slot = insert_sheet::XlsxSheetSlot {
        relationship: Relationship { id: id.into(), rel_type: relation.into(), target: target.into(), target_mode: mode },
        part_path: PART_PATH.into(), placement: None, content_type: content_type.into(), document: Document { root: Some(root) },
    };
    validate_sheet_slot(&entry, &sheets, "Authored", &slot).is_ok()
}
"""

rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(support + validator + "fn main() {" + "\n".join(rows) + "}")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual slot validator and independent openpyxl/lxml package checks matched {len(fixture)} cases")

prefixes = json.loads((mutations / "🧪️tests/🔬️unit/worksheet-slot-prefixes.json").read_text())
helper_begin = source.index("fn worksheet_relationship_attributes(")
helper = source[helper_begin:start]
program = "struct XmlAttr { name: String, value: String }\n" + helper + r"""
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let scope = args.get(3).map_or_else(Vec::new, |prefix| vec![(prefix.clone(), args[1].clone())]);
    let mut attrs = Vec::new();
    worksheet_relationship_attributes(&scope, &args[0], &args[1], args[2].clone(), &mut attrs);
    for attr in attrs { println!("{}={}", attr.name, attr.value); }
}
"""
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "prefix.rs"
    path.write_text(program)
    binary = path.parent / "prefix"
    subprocess.run([rustc, "--edition=2021", str(path), "-o", str(binary)], check=True)
    for case in prefixes:
        outer = case["ownerPrefix"]
        qualify = lambda name: f"{outer}:{name}" if outer else name
        inherited = case["inheritedPrefix"]
        args = [qualify("sheet"), rel, original_entry.get(rid_attr)]
        actual = dict(item.split("=", 1) for item in subprocess.check_output([str(binary), *args, *([inherited] if inherited else [])], text=True).splitlines())
        expected_prefix = case["expectedPrefix"]
        assert actual[f"{expected_prefix}:id"] == original_entry.get(rid_attr)
        assert (f"xmlns:{expected_prefix}" in actual) == case["local"]
        xmlns = f"xmlns:{outer}" if outer else "xmlns"
        workbook_elem, sheets_elem, sheet_elem = map(qualify, ("workbook", "sheets", "sheet"))
        prefix = case["existingPrefix"]
        declaration = f' xmlns:{prefix}="{rel}"'
        base_entry = f'<{sheet_elem}{"" if inherited else declaration} name="Original" sheetId="{existing.get("sheetId")}" {prefix}:id="{existing.get(rid_attr)}"/>'
        supplied = "".join(f' {key}="{value}"' for key, value in actual.items())
        new_entry = f'<{sheet_elem}{supplied} name="Authored" sheetId="{original_entry.get("sheetId")}"/>'
        xml = f'<{workbook_elem} {xmlns}="{main}"{declaration if inherited else ""}><{sheets_elem}>{base_entry}{new_entry}</{sheets_elem}></{workbook_elem}>'.encode()
        parsed = etree.fromstring(xml).findall(f".//{{{main}}}sheet")
        assert [node.get(rid_attr) for node in parsed] == [existing.get(rid_attr), original_entry.get(rid_attr)]
        output_with_prefixes = io.BytesIO()
        with zipfile.ZipFile(io.BytesIO(output.getvalue())) as archive, zipfile.ZipFile(output_with_prefixes, "w") as rewritten:
            for filename in archive.namelist():
                rewritten.writestr(filename, xml if filename == workbook_path else archive.read(filename))
        output_with_prefixes.seek(0)
        read = openpyxl.load_workbook(output_with_prefixes)
        assert read.sheetnames == ["Original", "Authored"], case
        read.close()
print(f"Actual prefix authoring and independent openpyxl/lxml workbook roundtrip matched {len(prefixes)} cases")

import re
from jsonschema import Draft7Validator
from referencing import Registry, Resource

restorations = json.loads((mutations / "🧪️tests/🔬️unit/worksheet-slot-restoration.json").read_text())
xml_part_schema = next(base.parents[4].glob("📰️xml/**/📸️snapshot/🔣️.json"))
xml_types = json.loads(xml_part_schema.read_text())
insert_schema = json.loads((mutations / "➕insert-sheet/🧬️schema/🔣️.json").read_text())
registry = Registry().with_resource(xml_types["$id"], Resource.from_contents(xml_types))
schema = Draft7Validator(insert_schema, registry=registry)
original = re.search(r"entry: (sheets\.children\[entry\.physical\]\.clone\(\)),", source).group(1)
inserted = re.search(r"index: physical, item: (slot\.entry\.clone\(\))", source).group(1)
restore_program = """
struct Sheets { children: Vec<String> }
struct Entry { physical: usize }
struct Slot { entry: String }
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let sheets = Sheets { children: args };
    let entry = Entry { physical: 1 };
""" + f"    let slot = Slot {{ entry: {original} }}; let restored = {inserted};\n" + """
    print!("{restored}");
}
"""
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "restore.rs"
    path.write_text(restore_program)
    binary = path.parent / "restore"
    subprocess.run([rustc, "--edition=2021", str(path), "-o", str(binary)], check=True)
    for case in restorations:
        prefix, entry_prefix, relation_prefix = (case[field] for field in ("ownerPrefix", "entryPrefix", "relationshipPrefix"))
        workbook_elem, sheets_elem, sheet_elem = (f"{prefix}:{item}" if prefix else item for item in ("workbook", "sheets", "sheet"))
        attribute_prefix = f"xmlns:{prefix}" if prefix else "xmlns"
        original_prefix = case["child"]
        first = f'<{sheet_elem} xmlns:first="{rel}" name="Original" sheetId="{existing.get("sheetId")}" first:id="{existing.get(rid_attr)}"/>'
        last = f'<{entry_prefix}:sheet xmlns:{entry_prefix}="{main}" xmlns:{relation_prefix}="{rel}" name="Authored" sheetId="{original_entry.get("sheetId")}" {relation_prefix}:id="{original_entry.get(rid_attr)}">{original_prefix}</{entry_prefix}:sheet>'
        restored = subprocess.check_output([str(binary), first, last], text=True)
        assert restored == last
        wrapper = f'<{workbook_elem} {attribute_prefix}="{main}"><{sheets_elem}>{first}{restored}</{sheets_elem}></{workbook_elem}>'.encode()
        parsed = etree.fromstring(wrapper).findall(f".//{{{main}}}sheet")
        assert parsed[1].prefix == entry_prefix and parsed[1].get(rid_attr) == original_entry.get(rid_attr)
        if original_prefix:
            assert etree.tostring(parsed[1][0]).decode() == original_prefix
        attr = lambda name, value: {"name": name, "value": value}
        entry_node = {"kind": "element", "name": f"{entry_prefix}:sheet", "attrs": [
            attr(f"xmlns:{entry_prefix}", main), attr(f"xmlns:{relation_prefix}", rel), attr("name", "Authored"),
            attr("sheetId", original_entry.get("sheetId")), attr(f"{relation_prefix}:id", original_entry.get(rid_attr)),
        ], "children": [{"kind": "comment", "text": parsed[1][0].text}] if original_prefix else []}
        slot = {"entry": entry_node, "relationship": {"id": original_entry.get(rid_attr), "relType": original_rel.get("Type"), "target": target, "targetMode": "internal"},
                "part_path": part_path, "content_type": original_type, "document": {}, "part_relationships": [],
                "placement": {"sheet_child_index": 1, "relationship_index": 1, "part_index": 2}}
        request = {"mutation": "insertSheet", "sheet": {"name": "Authored"}, "slot": slot}
        schema.validate(request)
        attrs = slot.pop("entry")["attrs"]
        slot["attrs"] = attrs
        assert not schema.is_valid(request)
        rewritten_workbook = io.BytesIO()
        with zipfile.ZipFile(io.BytesIO(output.getvalue())) as archive, zipfile.ZipFile(rewritten_workbook, "w") as rewritten:
            for filename in archive.namelist():
                rewritten.writestr(filename, wrapper if filename == workbook_path else archive.read(filename))
        rewritten_workbook.seek(0)
        read = openpyxl.load_workbook(rewritten_workbook)
        assert read.sheetnames == ["Original", "Authored"], case
        read.close()
print(f"Actual restoration slot expressions and independent lxml, openpyxl and JSON Schema checks matched {len(restorations)} cases")
