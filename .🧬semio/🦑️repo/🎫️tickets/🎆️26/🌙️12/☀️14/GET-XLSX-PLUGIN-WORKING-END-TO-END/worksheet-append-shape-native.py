"""Verify the worksheet-insert package shape with actual Rust projections and openpyxl."""

import io
import json
import pathlib
import posixpath
import re
import sqlite3
import subprocess
import sys
import tempfile
import zipfile

from lxml import etree
import openpyxl

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1]).resolve()
zip_source = (base.parents[4] / "🎒️zip/📦️opc/🔺️diff/🦀️.rs").read_text()
xlsx_source = (base / "🧬️schema/🔺️diff/🦀️.rs").read_text()
fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-shape.json").read_text())
main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
relations = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"

book = openpyxl.Workbook()
book.active.title = "Original"
before_bytes = io.BytesIO()
book.save(before_bytes)
book.create_sheet("New")
archive_bytes = io.BytesIO()
book.save(archive_bytes)
with zipfile.ZipFile(io.BytesIO(archive_bytes.getvalue())) as archive:
    workbook_path = "xl/workbook.xml"
    workbook = etree.fromstring(archive.read(workbook_path))
    sheets = workbook.find(f"{{{main}}}sheets")
    sheet = sheets[-1]
    assert sheet.get("name") == "New"
    workbook_child = workbook.index(sheets)
    entry_index = sheets.index(sheet)
    rels = etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
    relationship = next(row for row in rels if row.get("Id") == sheet.get(f"{{{relations}}}id"))
    target = relationship.get("Target")
    part = target.lstrip("/") if target.startswith("/") else f"xl/{target}"
    override = next(row for row in etree.fromstring(archive.read("[Content_Types].xml")) if row.get("PartName") == f"/{part}")
    assert etree.fromstring(archive.read(part)).find(f"{{{main}}}sheetData") is not None

support = r"""
pub const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const R_NS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";
pub const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
pub const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, R_NS_STRICT];
pub const REL_TYPE_WORKSHEET: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
pub const REL_TYPE_WORKSHEET_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet";
pub const WORKSHEET_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml";

mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {
    pub mod vocabulary { pub use crate::{REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, WORKSHEET_CONTENT_TYPE}; pub use crate::worksheet_part_ordinal::{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus}; pub use crate::{authored_worksheet_relationship_attributes, sheet_id, sheet_metadata, worksheet_title::{WorksheetTitleCursor, WorksheetTitleStep}, qualified_names::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor}, R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, WorksheetPartCollisionCursor}; }
    pub mod snapshot { pub type XlsxXmlPart = crate::PartRow; pub use crate::{append_metadata::{AppendMetadataCursor, AppendMetadataKind, AppendMetadataStep}, package_part_names::PackagePartNames, relationship_owner::WorksheetRelationshipCursor, WorkbookSheetNameCursor, WorkbookSheetNameStep, WorkbookSheetsCursor, WorksheetAttributeCursor, XlsxSnapshot}; }
} } } } }
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_zip;
extern crate self as semio_s_artifact_stdio_zip_opc;
mod schema { pub mod snapshot { pub use crate::{XmlAttr, XmlDocument, XmlNode}; } pub mod diff { pub use crate::{XmlDiff, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlElementDiff, XmlNodeDiff}; } }
mod opc { pub use crate::{OpcPackage, OpcRelationship, OpcRelationshipOwners, relationship_target::RelationshipTargetCursor}; pub mod diff { pub use crate::{OpcContentTypeInsertion, OpcContentTypeRow, OpcRelationshipInsertion}; } }

#[derive(Clone, Default)]
pub struct OpcContentTypeInsertion { index: usize, row: OverrideRow }
#[derive(Clone, Default)]
pub struct OverrideRow { content_type: String, name: String }
#[derive(Clone, Default)]
struct ContentTypeModification { patch: ContentTypePatch }
#[derive(Clone, Default)]
struct ContentTypePatch { content_type: Option<String> }
#[derive(Default)]
struct OpcContentTypeEntriesDelta { inserted: Vec<OpcContentTypeInsertion>, removed: Vec<OpcContentTypeRemoval>, moved: Vec<()>, modified: Vec<ContentTypeModification> }
enum OpcContentTypeEdit<'a> { Insert(&'a OpcContentTypeInsertion), Remove(&'a OpcContentTypeRemoval), Move(&'a ()), Modify(&'a ContentTypeModification) }
#[derive(Default)]
struct OpcContentTypesDiff { defaults: Option<OpcContentTypeEntriesDelta>, overrides: Option<OpcContentTypeEntriesDelta> }

#[derive(Clone, PartialEq)]
enum OpcTargetMode { Internal, External }
#[derive(Clone)]
pub struct RelationshipRow { id: String, rel_type: String, target: String, target_mode: OpcTargetMode }
#[derive(Clone)]
pub struct OpcRelationshipInsertion { index: usize, row: RelationshipRow }
struct RelationshipPatch { effective: bool }
impl RelationshipPatch { fn is_empty(&self) -> bool { !self.effective } }
struct RelationshipModification { patch: RelationshipPatch }
#[derive(Default)]
struct OpcRelationshipsDelta { inserted: Vec<OpcRelationshipInsertion>, removed: Vec<OpcRelationshipRemoval>, moved: Vec<()>, modified: Vec<RelationshipModification> }
enum OpcRelationshipEdit<'a> { Insert(&'a OpcRelationshipInsertion), Remove(&'a OpcRelationshipRemoval), Move(&'a ()), Modify(&'a RelationshipModification) }
#[derive(Default)]
struct OwnerPatch { relationships: OpcRelationshipsDelta }
#[derive(Default)]
struct OpcOwnerModification { id: String, patch: OwnerPatch }
#[derive(Default)]
struct OpcOwnersDelta { inserted: Vec<()>, removed: Vec<()>, moved: Vec<()>, modified: Vec<OpcOwnerModification> }
#[derive(Default)]
struct OpcDiff { comment: Option<String>, parts: Option<()>, content_types: Option<OpcContentTypesDiff>, relationships: Option<OpcOwnersDelta> }

#[derive(Clone)]
pub struct XmlAttr { name: String, value: String }
#[derive(Clone)]
pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text }
#[derive(Clone, Default)]
pub struct XmlDocument { root: Option<XmlNode>, prolog: Vec<XmlNode>, epilog: Vec<XmlNode>, declaration: Option<String>, doctype: Option<String> }
#[derive(Clone)]
pub struct XmlChildAdded { index: usize, item: XmlNode }
#[derive(Clone)]
pub struct XmlChildModified { index: usize, diff: XmlNodeDiff }
#[derive(Clone)]
pub enum XmlNodeDiff { Element(XmlElementDiff) }
#[derive(Clone, Default)]
pub struct XmlElementDiff { name: Option<String>, attributes: Option<XmlAttributesDiff>, children: Option<XmlChildrenDiff> }
#[derive(Clone, Default)]
pub struct XmlAttributesDiff { order: Vec<String>, removed: Vec<String>, added: Vec<XmlAttr>, modified: Vec<XmlAttrModified> }
#[derive(Clone)]
pub struct XmlAttrModified { name: String, value: String }
#[derive(Clone, Default)]
struct XmlChildrenDiff { added: Vec<XmlChildAdded>, removed: Vec<usize>, modified: Vec<XmlChildModified> }
#[derive(Clone, Default)]
pub struct XmlDiff { root: Option<XmlNodeDiff>, prolog: Option<Vec<XmlNode>>, epilog: Option<Vec<XmlNode>>, doctype: Option<Option<String>>, declaration: Option<Option<String>> }

#[derive(Clone)]
pub struct PartRow { path: String, content_type: String, document: XmlDocument }
#[derive(Clone)]
pub struct XlsxXmlPartInsertion { index: usize, row: PartRow }
#[derive(Clone)]
struct WorkbookPatch { content_type: Option<String>, document: Option<XmlDiff> }
#[derive(Clone)]
struct WorkbookRow { id: String, patch: WorkbookPatch }
#[derive(Default)]
struct XmlPartsDelta { inserted: Vec<XlsxXmlPartInsertion>, modified: Vec<WorkbookRow>, removed: Vec<XlsxXmlPartRemoval>, moved: Vec<()> }
pub struct XlsxDiff { opc: Option<OpcDiff>, xml_parts: Option<XmlPartsDelta> }

fn children(children: XmlChildrenDiff) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() })
}
fn candidate(workbook_path: &str, part: &str, target: &str, relation_type: &str, relationship_id: &str, override_name: &str, content_type: &str, child: usize, index: usize) -> XlsxDiff {
    let workbook_list = children(XmlChildrenDiff {
        added: vec![XmlChildAdded { index, item: XmlNode::Element { name: "sheet".into(), attrs: vec![
            XmlAttr { name: "name".into(), value: "New".into() }, XmlAttr { name: "sheetId".into(), value: "2".into() },
            XmlAttr { name: "xmlns:r".into(), value: R_NS.into() }, XmlAttr { name: "r:id".into(), value: relationship_id.into() },
        ], children: vec![] } }],
        ..Default::default()
    });
    let root = children(XmlChildrenDiff {
        modified: vec![XmlChildModified { index: child, diff: workbook_list }],
        ..Default::default()
    });
    XlsxDiff {
        opc: Some(OpcDiff {
            content_types: Some(OpcContentTypesDiff { overrides: Some(OpcContentTypeEntriesDelta {
                inserted: vec![OpcContentTypeInsertion { index: 0, row: OverrideRow { content_type: content_type.into(), name: override_name.into() } }],
                ..Default::default()
            }), defaults: None }),
            relationships: Some(OpcOwnersDelta { modified: vec![OpcOwnerModification {
                id: workbook_path.into(), patch: OwnerPatch { relationships: OpcRelationshipsDelta { inserted: vec![
                    OpcRelationshipInsertion { index: 0, row: RelationshipRow { id: relationship_id.into(), rel_type: relation_type.into(), target: target.into(), target_mode: OpcTargetMode::Internal } }
                ], ..Default::default() } },
            }], ..Default::default() }),
            ..Default::default()
        }),
        xml_parts: Some(XmlPartsDelta {
            inserted: vec![XlsxXmlPartInsertion { index: 0, row: PartRow { path: part.into(), content_type: content_type.into(), document: XmlDocument { root: Some(XmlNode::Element {
                name: "worksheet".into(), attrs: vec![XmlAttr { name: "xmlns".into(), value: SML_NS.into() }], children: vec![
                    XmlNode::Element { name: "sheetData".into(), attrs: vec![], children: vec![] },
                ],
            }), ..Default::default() } } }],
            modified: vec![WorkbookRow { id: workbook_path.into(), patch: WorkbookPatch {
                content_type: None, document: Some(XmlDiff { root: Some(root), ..Default::default() })
            } }],
            ..Default::default()
        }),
    }
}
fn check(change: &str, accepted: bool, mut diff: XlsxDiff, part_path: &str, expected_target: &str, child: usize, index: usize) {
    let package = diff.opc.as_mut().unwrap();
    let types = package.content_types.as_mut().unwrap();
    let overrides = types.overrides.as_mut().unwrap();
    let relationships = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships;
    let xml_parts = diff.xml_parts.as_mut().unwrap();
    let part = &mut xml_parts.modified[0].patch;
    let document = part.document.as_mut().unwrap();
    let XmlNodeDiff::Element(root) = document.root.as_mut().unwrap();
    let workbook = root.children.as_mut().unwrap();
    let XmlNodeDiff::Element(sheets) = &mut workbook.modified[0].diff;
    let list = sheets.children.as_mut().unwrap();
    match change {
        "none" => {},
        "metadata" => workbook.modified.push(XmlChildModified { index: 42, diff: XmlNodeDiff::Element(Default::default()) }),
        "comment" => package.comment = Some("unrelated".into()),
        "opaquePart" => package.parts = Some(()),
        "defaultType" => types.defaults = Some(Default::default()),
        "extraOverride" => { let row = overrides.inserted[0].clone(); overrides.inserted.push(row); },
        "secondRelationship" => { let row = relationships.inserted[0].clone(); relationships.inserted.push(row); },
        "extraXmlPart" => { let row = xml_parts.inserted[0].clone(); xml_parts.inserted.push(row); },
        "partContentType" => part.content_type = Some("application/xml".into()),
        "prolog" => document.prolog = Some(vec![]),
        "workbookChildAdd" => workbook.added.push(list.added[0].clone()),
        "sheetsChildRemoval" => list.removed.push(0),
        "secondSheet" => { let node = list.added[0].clone(); list.added.push(node); },
        "external" => relationships.inserted[0].row.target_mode = OpcTargetMode::External,
        "foreignType" => relationships.inserted[0].row.rel_type = "urn:other/worksheet".into(),
        "textEntry" => list.added[0].item = XmlNode::Text,
        _ => panic!("unknown shape case {change}"),
    }
    let found = diff.worksheet_insert_shape();
    assert_eq!(found.is_some(), accepted, "{change}");
    if let Some(found) = found {
        assert_eq!(found.workbook_part, found.relationship_owner);
        assert_eq!(found.sheets_child, child);
        assert_eq!(found.entry.index, index);
        assert_eq!(found.part.row.path, part_path);
        assert_eq!(found.relationship.row.target, expected_target);
        assert_eq!(found.override_entry.row.name, format!("/{part_path}"));
        assert_eq!(found.metadata.len(), usize::from(change == "metadata"));
    }
}
"""

def piece(source, first, next_):
    start = source.index(first)
    return source[start:source.index(next_, start)]

zip_impl = piece(zip_source, "impl OpcContentTypeEntriesDelta {", "impl OpcDiff {")
zip_impl += piece(zip_source, "impl OpcRelationshipsDelta {", "impl OpcDiff {")
zip_impl += "impl OpcDiff {\n" + piece(zip_source, "    /// 📦 Borrows the two OPC insertions", "    /// 🔍 Identifies a pure, single relationship owner") + "}\n"
xlsx_impl = piece(xlsx_source, "/// 🧩 Borrows the package lanes", "    /// 📄 Lends the sole changed XML document") + "}\n"
target = posixpath.relpath(part, posixpath.dirname(workbook_path))
with zipfile.ZipFile(io.BytesIO(before_bytes.getvalue())) as archive:
    original_ids = [row.get("Id") for row in etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))]
candidate_id = next(f"rId{n}" for n in range(1, len(original_ids) + 2) if f"rId{n}" not in original_ids)
fields = ", ".join(json.dumps(value) for value in (workbook_path, part, target, relationship.get("Type"), candidate_id, override.get("PartName"), override.get("ContentType")))
candidate = f"candidate({fields}, {workbook_child}, {entry_index})"
checks = "\n".join(f"check({json.dumps(case['change'])}, {str(case['expected']).lower()}, {candidate}, {json.dumps(part)}, {json.dumps(target)}, {workbook_child}, {entry_index});" for case in fixtures)
link_tests = json.loads((base / "🧬️schema/🔺️diff/worksheet-insert-link.json").read_text())
link_checks = []
for case in link_tests:
    variant = case["change"]
    book_key, owner_key, item_target, item_part, override_key = workbook_path, workbook_path, target, part, override.get("PartName")
    if variant == "owner":
        owner_key += ".other"
    elif variant == "absoluteTarget":
        item_target = "/" + item_target
    elif variant == "dotTarget":
        item_target = "./" + item_target
    elif variant == "zeroOrdinal":
        item_target = "worksheets/sheet02.xml"
    elif variant == "partPath":
        item_part += ".other"
    elif variant == "overrideName":
        override_key = item_part
    elif variant in ("rootWorkbook", "longParent"):
        parent = "" if variant == "rootWorkbook" else "é" * 4096 + "/"
        book_key = owner_key = parent + "workbook.xml"
        item_part = parent + item_target
        override_key = "/" + item_part
    match = re.fullmatch(r"worksheets/sheet([1-9][0-9]*)\.xml", item_target, flags=re.IGNORECASE | re.ASCII)
    linked = owner_key == book_key and override_key == "/" + item_part and posixpath.join(posixpath.dirname(book_key), item_target) == item_part
    expected = int(match.group(1)) if match and linked else None
    assert expected == case["ordinal"], case
    ordinal = "None" if expected is None else f"Some({expected})"
    link_checks.append(f"check_link({json.dumps(variant)}, {ordinal}, {candidate});")
checks += "\n" + "\n".join(link_checks)
ordinal_path = base / "🧬️schema/🗣️vocabulary/worksheet-part-ordinal.rs"
link_path = base / "🧬️schema/🔺️diff/worksheet-insert-link.rs"
support += f"\n#[path = {json.dumps(str(ordinal_path), ensure_ascii=False)}] mod worksheet_part_ordinal;\n"
support += f"\n#[path = {json.dumps(str(link_path), ensure_ascii=False)}] mod worksheet_insert_link;\npub use worksheet_insert_link::WorksheetInsertLinkCursor;\n"

support += r'''

#[derive(Clone, Default)]
pub struct OfficeRelationshipOwners(Vec<(String, Vec<RelationshipRow>)>);
impl OfficeRelationshipOwners {
    pub fn as_rows(&self) -> &[(String, Vec<RelationshipRow>)] { &self.0 }
    pub fn groups(&self) -> impl Iterator<Item = (&str, &[RelationshipRow])> { self.0.iter().map(|(key, rows)| (key.as_str(), rows.as_slice())) }
}
#[derive(Clone, Default)]
pub struct ContentTypes { defaults: Vec<(String, String)>, overrides: Vec<(String, String)> }
#[derive(Clone, Default)]
pub struct OpcPackage {
    relationships: OfficeRelationshipOwners,
    parts: Vec<PartRow>,
    content_types: ContentTypes,
}
pub struct XlsxSnapshot { xml_parts: Vec<PartRow>, opc: OpcPackage }

fn check_inventory(
    change: &str,
    accepted: bool,
    mut diff: XlsxDiff,
    workbook_xml: &[&str],
    opc_overrides: &[&str],
    workbook_ids: &[&str],
) {
    let parts = workbook_xml.iter().map(|name| PartRow { path: (*name).into(), content_type: String::new(), document: Default::default() }).collect();
    let rows = workbook_ids.iter().map(|id| RelationshipRow {
        id: (*id).into(), target: String::new(), rel_type: String::new(), target_mode: OpcTargetMode::Internal,
    }).collect();
    let mut original = XlsxSnapshot { xml_parts: parts, opc: OpcPackage {
        relationships: OfficeRelationshipOwners(vec![("xl/workbook.xml".into(), rows)]),
        content_types: ContentTypes { defaults: Vec::new(), overrides: opc_overrides.iter().map(|name| ((*name).into(), String::new())).collect() },
        ..Default::default()
    }};
    let mut workbook_part = original.xml_parts.iter().position(|part| part.path == "xl/workbook.xml").unwrap();
    let package = diff.opc.as_mut().unwrap();
    let override_entry = &mut package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0];
    let relationship = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0];
    let part = &mut diff.xml_parts.as_mut().unwrap().inserted[0];
    match change {
        "none" => {},
        "wrongWorkbook" => workbook_part = original.xml_parts.iter().position(|part| part.path != "xl/workbook.xml").unwrap(),
        "occupiedId" => relationship.row.id = workbook_ids[0].into(),
        "relationshipIndex" => relationship.index = usize::MAX,
        "partIndex" => part.index = usize::MAX,
        "overrideIndex" => override_entry.index = usize::MAX,
        "opaqueAlias" => original.opc.parts.push(PartRow { path: part.row.path.to_ascii_uppercase(), content_type: String::new(), document: Default::default() }),
        "overrideAlias" => original.opc.content_types.overrides.push((format!("/{}", part.row.path.to_ascii_uppercase()), String::new())),
        _ => panic!("unknown inventory case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_insert_inventory::WorksheetInsertInventoryCursor::default();
        assert_eq!(cursor.advance(&original, workbook_part, &diff, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&original, workbook_part, &diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("inventory validation did not settle");
        assert_eq!(actual.is_some(), accepted, "{change} grant {grant}");
        if let Some(inventory) = actual {
            assert_eq!(inventory.workbook_part, workbook_part);
            assert_eq!(inventory.part_ordinal, 2);
            assert_eq!(original.opc.relationships.as_rows()[inventory.relationship_owner].0, "xl/workbook.xml");
            let other = XlsxSnapshot { xml_parts: vec![], opc: OpcPackage::default() };
            assert!(cursor.advance(&other, workbook_part, &diff, grant).is_err());
        }
    }
}

'''
inventory_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-insert-inventory.json").read_text())
with zipfile.ZipFile(io.BytesIO(before_bytes.getvalue())) as archive:
    original_xml = [name for name in archive.namelist() if name.endswith(".xml") and name != "[Content_Types].xml"]
    original_overrides = [row.get("PartName") for row in etree.fromstring(archive.read("[Content_Types].xml")) if row.get("PartName")]
    original_ids = [row.get("Id") for row in etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))]
emitted_checks = []
def array(values):
    return "&[" + ", ".join(json.dumps(value) for value in values) + "]"
for case in inventory_fixtures:
    change = case["change"]
    names = original_xml + original_overrides
    if change == "opaqueAlias":
        names.append(part.upper())
    elif change == "overrideAlias":
        names.append("/" + part.upper())
    with sqlite3.connect(":memory:") as sql:
        sql.execute("create table occupied(path text collate nocase)")
        sql.executemany("insert into occupied values (?)", [(p.lstrip("/"),) for p in names])
        occupied = sql.execute("select 1 from occupied where path = ?", (part,)).fetchone() is not None
    original_workbook = workbook_path if change != "wrongWorkbook" else next(path for path in original_xml if path != workbook_path)
    assert change != "wrongWorkbook" or original_workbook != workbook_path
    relation_id = original_ids[0] if change == "occupiedId" else candidate_id
    indexes = (len(original_xml), len(original_ids), len(original_overrides))
    bounds = tuple(limit + 1 if change == key else 0 for key, limit in zip(("partIndex", "relationshipIndex", "overrideIndex"), indexes))
    accepted = original_workbook == workbook_path and not occupied and relation_id not in original_ids and all(index <= limit for index, limit in zip(bounds, indexes))
    assert accepted == case["expected"], case
    emitted_checks.append(f"check_inventory({json.dumps(change)}, {str(accepted).lower()}, {candidate}, {array(original_xml)}, {array(original_overrides)}, {array(original_ids)});")
checks += "\n" + "\n".join(emitted_checks)
inventory_path = base / "🧬️schema/🔺️diff/worksheet-insert-inventory.rs"
inventory_names = base / "🧬️schema/📸️snapshot/package-part-names.rs"
relationship_owner = base / "🧬️schema/📘️workbook-selection/relationship-owner.rs"
selection = (base / "🧬️schema/🗣️vocabulary/worksheet-part-selection.rs").read_text()
support += f"\n#[path = {json.dumps(str(inventory_path), ensure_ascii=False)}] mod worksheet_insert_inventory;\n"
support += f"\n#[path = {json.dumps(str(inventory_names), ensure_ascii=False)}] mod package_part_names;\n"
support += f"\n#[path = {json.dumps(str(relationship_owner), ensure_ascii=False)}] mod relationship_owner;\n"
support += selection[selection.index("/// 🛡️ Finds a case-equivalent package part"):]

support += r'''

fn check_location(change: &str, expected: bool, mut diff: XlsxDiff, mut root: XmlNode) {
    let XmlNode::Element { name, attrs, children } = &mut root else { panic!("workbook element") };
    let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
    let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap();
    let modifier = &mut workbook.children.as_mut().unwrap().modified[0];
    let XmlNodeDiff::Element(sheets) = &mut modifier.diff;
    let entry = &mut sheets.children.as_mut().unwrap().added[0];
    let XmlNode::Element { name: sheets_name, attrs: sheets_attrs, children: sheets_children } = &mut children[modifier.index] else { panic!("sheets element") };
    match change {
        "none" => {},
        "prefixedWorkbook" => {
            *name = "m:workbook".into();
            attrs.push(XmlAttr { name: "xmlns:m".into(), value: SML_NS.into() });
        },
        "wrongRoot" => *name = "book".into(),
        "unboundRoot" => *name = "unbound:workbook".into(),
        "foreignContainer" => {
            *sheets_name = "ext:sheets".into();
            sheets_attrs.push(XmlAttr { name: "xmlns:ext".into(), value: "urn:foreign".into() });
        },
        "wrongChild" => modifier.index = usize::MAX,
        "insertBeforeLast" => entry.index = 0,
        "staleTrailingComment" | "afterTrailingComment" => {
            sheets_children.push(XmlNode::Text);
            if change == "afterTrailingComment" { entry.index += 1; }
        }
        _ => panic!("unknown workbook location case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_insert_inventory::WorksheetAppendLocationCursor::default();
        assert_eq!(cursor.advance(&root, &diff, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&root, &diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("workbook location did not settle");
        assert_eq!(actual.is_some(), expected, "{change} grant {grant}");
        if let Some(location) = actual {
            let shape = diff.worksheet_insert_shape().unwrap();
            assert_eq!(location.sheets_child, shape.sheets_child);
            assert_eq!(location.entry_index, shape.entry.index);
            assert_eq!(location.namespace, SML_NS);
            assert!(cursor.advance(&root.clone(), &diff, grant).is_err());
        }
    }
}

'''
location_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-location.json").read_text())
with zipfile.ZipFile(io.BytesIO(before_bytes.getvalue())) as archive:
    original_workbook_xml = archive.read(workbook_path)
    package_relationships = etree.fromstring(archive.read("_rels/.rels"))
    original_workbook_target = next(row.get("Target") for row in package_relationships if row.get("Type") == f"{relations}/officeDocument")
    assert original_workbook_target.lstrip("/") == workbook_path

def model_xml(element, inherited):
    if not isinstance(element.tag, str):
        return "XmlNode::Text"
    qualified = f"{element.prefix}:{etree.QName(element).localname}" if element.prefix else etree.QName(element).localname
    attrs = [(f"xmlns:{prefix}" if prefix else "xmlns", uri) for prefix, uri in element.nsmap.items() if inherited.get(prefix) != uri]
    for key, value in element.attrib.items():
        name = etree.QName(key)
        prefix = next((candidate for candidate, uri in element.nsmap.items() if candidate and uri == name.namespace), None)
        attrs.append((f"{prefix}:{name.localname}" if prefix else name.localname, value))
    attrs = ", ".join(f"XmlAttr {{ name: {json.dumps(key)}.into(), value: {json.dumps(value)}.into() }}" for key, value in attrs)
    children = ", ".join(model_xml(node, element.nsmap) for node in element)
    return f"XmlNode::Element {{ name: {json.dumps(qualified)}.into(), attrs: vec![{attrs}], children: vec![{children}] }}"

location_checks = []
for case in location_fixtures:
    change = case["change"]
    source_xml = original_workbook_xml
    if change == "prefixedWorkbook":
        source_xml = source_xml.replace(b"<workbook ", f'<m:workbook xmlns:m="{main}" '.encode(), 1).replace(b"</workbook>", b"</m:workbook>", 1)
    if change == "unboundRoot":
        source_xml = source_xml.replace(b"<workbook ", b"<unbound:workbook ", 1).replace(b"</workbook>", b"</unbound:workbook>", 1)
    try:
        prior = etree.fromstring(source_xml)
    except etree.XMLSyntaxError:
        accepted = False
    else:
        sheet_list = prior.find(f"{{{main}}}sheets")
        patch_child = workbook_child
        patch_entry = entry_index
        if change == "wrongRoot":
            prior.tag = f"{{{main}}}book"
        elif change == "foreignContainer":
            sheet_list.tag = "{urn:foreign}sheets"
        elif change == "wrongChild":
            patch_child += len(prior)
        elif change == "insertBeforeLast":
            patch_entry = 0
        elif change in ("staleTrailingComment", "afterTrailingComment"):
            sheet_list.append(etree.Comment("retained comment"))
            patch_entry += int(change == "afterTrailingComment")
        sheet_list = prior.find(f"{{{main}}}sheets")
        accepted = prior.tag == f"{{{main}}}workbook" and sheet_list is not None and prior.index(sheet_list) == patch_child and len(sheet_list) == patch_entry
    assert accepted == case["expected"], case
    root_model = model_xml(etree.fromstring(original_workbook_xml), {})
    location_checks.append(f"check_location({json.dumps(change)}, {str(accepted).lower()}, {candidate}, {root_model});")
checks += "\n" + "\n".join(location_checks)
qualified_names = base / "🧬️schema/🗣️vocabulary/🏷️qualified-names/🦀️.rs"
sheet_selection = (base / "🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs").read_text()
support += f"\n#[path = {json.dumps(str(qualified_names), ensure_ascii=False)}] mod qualified_names;\n"
support += "\nuse qualified_names::{WorksheetNamespaceCursor, WorksheetQualifiedNameCursor};\n"
support += sheet_selection[sheet_selection.index("/// 📚️ Resumable selection of the first SpreadsheetML"):sheet_selection.index("/// 📦️ Incremental first-match XML part lookup")]

support += r'''

fn check_entry(change: &str, expected: bool, mut diff: XlsxDiff, root: XmlNode) {
    let package = diff.opc.as_mut().unwrap();
    let relationship = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0].row;
    let xml_parts = diff.xml_parts.as_mut().unwrap();
    let XmlNode::Element { attrs: part_namespace, children: data, .. } = xml_parts.inserted[0].row.document.root.as_mut().unwrap() else { panic!("worksheet part") };
    let XmlNodeDiff::Element(workbook) = xml_parts.modified[0].patch.document.as_mut().unwrap().root.as_mut().unwrap();
    let XmlNodeDiff::Element(sheets) = &mut workbook.children.as_mut().unwrap().modified[0].diff;
    let XmlNode::Element { name, attrs, .. } = &mut sheets.children.as_mut().unwrap().added[0].item else { panic!("new entry") };
    match change {
        "none" => {},
        "badName" => attrs[0].value = "A/B".into(),
        "wideUtf16" => attrs[0].value = "😀".repeat(16),
        "blankName" => attrs[0].value = " \u{2003}".into(),
        "nonemptyPart" => data.push(XmlNode::Text),
        "wrongRelationshipId" => attrs[3].value.push_str("0"),
        "wrongRelationshipNamespace" => attrs[2].value = "urn:wrong".into(),
        "wrongRelationshipOrdinal" => { relationship.id = "rId02".into(); attrs[3].value.clone_from(&relationship.id); },
        "zeroSheetId" => attrs[1].value = "0".into(),
        "largeSheetId" => attrs[1].value = "4294967296".into(),
        "wrongEntryPrefix" => *name = "ext:sheet".into(),
        "wrongPartNamespace" => part_namespace[0].value = SML_NS_STRICT.into(),
        _ => panic!("unknown worksheet entry case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_insert_inventory::WorksheetAppendEntryCursor::default();
        assert_eq!(cursor.advance(&root, &diff, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&root, &diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("worksheet entry did not settle");
        assert_eq!(actual.is_some(), expected, "{change} grant {grant}");
        if let Some(entry) = actual {
            assert_eq!(entry.sheet_id, 2);
            assert!(entry.relationship_ordinal > 0);
        }
    }
}

'''
entry_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-entry.json").read_text())
entry_checks = []
for case in entry_fixtures:
    change = case["change"]
    name, sheet_id, ref_id, local_id, rel_ns, part_ns = "New", "2", candidate_id, candidate_id, relations, main
    entry_prefix = ""
    if change == "badName":
        name = "A/B"
    elif change == "wideUtf16":
        name = "😀" * 16
    elif change == "blankName":
        name = " \u2003"
    elif change == "wrongRelationshipId":
        local_id += "0"
    elif change == "wrongRelationshipNamespace":
        rel_ns = "urn:wrong"
    elif change == "wrongRelationshipOrdinal":
        ref_id = local_id = "rId02"
    elif change == "zeroSheetId":
        sheet_id = "0"
    elif change == "largeSheetId":
        sheet_id = "4294967296"
    elif change == "wrongEntryPrefix":
        entry_prefix = "ext:"
    elif change == "wrongPartNamespace":
        part_ns = "http://purl.oclc.org/ooxml/spreadsheetml/main"
    entry_xml = etree.fromstring(f'<{entry_prefix}sheet xmlns="{main}" xmlns:ext="urn:ext" xmlns:r="{rel_ns}" name="{name}" sheetId="{sheet_id}" r:id="{local_id}"/>'.encode())
    extra = "<!-- subtree payload -->" if change == "nonemptyPart" else ""
    part_xml = etree.fromstring(f'<worksheet xmlns="{part_ns}"><sheetData/>{extra}</worksheet>'.encode())
    accepted = (
        entry_xml.tag == f"{{{main}}}sheet"
        and 0 < int(entry_xml.get("sheetId")) <= 2**32 - 1
        and entry_xml.get(f"{{{relations}}}id") == ref_id
        and re.fullmatch(r"rId[1-9][0-9]*", ref_id) is not None
        and bool(name.strip()) and len(name.encode("utf-16-le")) <= 62
        and not any(ch in ":\\/?*[]" for ch in name)
        and part_xml.tag == f"{{{main}}}worksheet"
        and len(part_xml) == 1 and part_xml[0].tag == f"{{{main}}}sheetData"
    )
    assert accepted == case["expected"], case
    root_model = model_xml(etree.fromstring(original_workbook_xml), {})
    entry_checks.append(f"check_entry({json.dumps(change)}, {str(accepted).lower()}, {candidate}, {root_model});")
checks += "\n" + "\n".join(entry_checks)
vocab = base / "🧬️schema/🗣️vocabulary"
authored = (vocab / "worksheet-relationship-slot.rs").read_text()
support += piece(authored, "/// 🔏 Chooses a local declaration", "/// 🗺️ The Office relationship namespace")
for module, file in (("sheet_id", "sheet-id.rs"), ("worksheet_title", "worksheet-title.rs")):
    support += f"\n#[path = {json.dumps(str(vocab / file), ensure_ascii=False)}] pub mod {module};\n"

support += r'''

fn check_roster(change: &str, expected: bool, mut diff: XlsxDiff, mut root: XmlNode) {
    let XmlNode::Element { children, .. } = &mut root else { panic!("workbook element") };
    let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
    let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap();
    let modifier = &mut workbook.children.as_mut().unwrap().modified[0];
    let XmlNodeDiff::Element(sheets) = &mut modifier.diff;
    let added = &mut sheets.children.as_mut().unwrap().added[0];
    let XmlNode::Element { attrs: added_attrs, .. } = &mut added.item else { panic!("new entry") };
    let XmlNode::Element { children: existing, .. } = &mut children[modifier.index] else { panic!("sheet list") };
    let XmlNode::Element { name, attrs, .. } = &mut existing[0] else { panic!("existing sheet") };
    match change {
        "none" => {},
        "duplicateName" => attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "nEW".into(),
        "unicodeFoldDuplicate" => {
            attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "K3".into();
            added_attrs[0].value = "K3".into();
        },
        "contextualSigmaPeer" => attrs.iter_mut().find(|attr| attr.name == "name").unwrap().value = "ΟΣ".into(),
        "duplicateSheetId" => attrs.iter_mut().find(|attr| attr.name == "sheetId").unwrap().value = "02".into(),
        "invalidSheetId" => attrs.iter_mut().find(|attr| attr.name == "sheetId").unwrap().value = "-1".into(),
        "prefixedPeer" => {
            *name = "m:sheet".into();
            attrs.push(XmlAttr { name: "xmlns:m".into(), value: SML_NS.into() });
        },
        "lastComment" => {
            existing.push(XmlNode::Text);
            added.index += 1;
        },
        "nonAsciiTitle" => added_attrs[0].value = "Über".into(),
        _ => panic!("unknown workbook roster case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_insert_inventory::WorksheetAppendRosterCursor::default();
        assert_eq!(cursor.advance(&root, &diff, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&root, &diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("worksheet roster did not settle");
        assert_eq!(actual.is_some(), expected, "{change} grant {grant}");
        if let Some(roster) = actual {
            assert_eq!(roster.sheet_count, 1);
            assert_eq!(roster.last_sheet_child, Some(0));
        }
    }
}

'''
roster_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-roster.json").read_text())
roster_checks = []
for case in roster_fixtures:
    change = case["change"]
    prior = etree.fromstring(original_workbook_xml).find(f"{{{main}}}sheets")[0]
    target_title = "New"
    if change == "duplicateName":
        prior.set("name", "nEW")
    elif change == "unicodeFoldDuplicate":
        prior.set("name", "K3")
        target_title = "K3"
    elif change == "contextualSigmaPeer":
        prior.set("name", "ΟΣ")
    elif change == "duplicateSheetId":
        prior.set("sheetId", "02")
    elif change == "invalidSheetId":
        prior.set("sheetId", "-1")
    elif change == "nonAsciiTitle":
        target_title = "Über"
    accepted = target_title.isascii() and prior.get("name").lower() != target_title.lower() and prior.get("sheetId").isdigit() and int(prior.get("sheetId")) != 2
    assert accepted == case["expected"], case
    root_model = model_xml(etree.fromstring(original_workbook_xml), {})
    roster_checks.append(f"check_roster({json.dumps(change)}, {str(accepted).lower()}, {candidate}, {root_model});")
checks += "\n" + "\n".join(roster_checks)

support += r'''

fn check_metadata(
    change: &str,
    expected: bool,
    mut diff: XlsxDiff,
    mut root: XmlNode,
    authored: &[(usize, &[(usize, &[&str], &[(&str, &str)])])],
) {
    let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
    let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap();
    let modified = &mut workbook.children.as_mut().unwrap().modified;
    for (container, items) in authored {
        let views = items.iter().map(|(index, order, fields)| XmlChildModified {
            index: *index,
            diff: XmlNodeDiff::Element(XmlElementDiff {
                attributes: Some(XmlAttributesDiff {
                    order: order.iter().map(|name| (*name).into()).collect(),
                    modified: fields.iter().map(|(name, value)| XmlAttrModified { name: (*name).into(), value: (*value).into() }).collect(),
                    ..Default::default()
                }),
                ..Default::default()
            }),
        }).collect();
        modified.push(XmlChildModified { index: *container, diff: children(XmlChildrenDiff { modified: views, ..Default::default() }) });
    }
    match change {
        "none" | "multiView" => {},
        "missingContainer" => { modified.pop(); },
        "unrelatedContainer" => modified.push(XmlChildModified { index: usize::MAX, diff: XmlNodeDiff::Element(Default::default()) }),
        "invalidOriginal" => {
            let XmlNode::Element { children, .. } = &mut root else { panic!("workbook element") };
            let XmlNode::Element { children: views, .. } = &mut children[modified[1].index] else { panic!("workbook views") };
            let XmlNode::Element { attrs, .. } = &mut views[0] else { panic!("view") };
            attrs[1].value = "-1".into();
        },
        _ => {
            let XmlNodeDiff::Element(views) = &mut modified[1].diff;
            let item = &mut views.children.as_mut().unwrap().modified[0];
            let XmlNodeDiff::Element(view) = &mut item.diff;
            let attributes = view.attributes.as_mut().unwrap();
            match change {
                "missingField" => { attributes.modified.pop(); },
                "wrongValue" => attributes.modified[0].value = "+0011".into(),
                "wrongSpelling" => attributes.modified[0].value = "+010".into(),
                "wrongOrder" => attributes.order.swap(0, 1),
                "addedAttr" => attributes.added.push(XmlAttr { name: "unrelated".into(), value: "x".into() }),
                "relocatedItem" => item.index = usize::MAX,
                _ => panic!("unknown workbook metadata case {change}"),
            }
        }
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_append_metadata_match::WorksheetAppendMetadataCursor::default();
        assert_eq!(cursor.advance(&root, SML_NS, 1, &diff, 0), Ok((0, false)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&root, SML_NS, 1, &diff, grant) {
            Ok((used, ready)) => {
                assert!(used <= grant);
                ready.then_some(true)
            },
            Err(_) => Some(false),
        }).expect("workbook metadata did not settle");
        assert_eq!(actual, expected, "{change} grant {grant}");
    }
}

'''
metadata_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-metadata-match.json").read_text())
metadata_checks = []
for case in metadata_fixtures:
    change = case["change"]
    root = etree.fromstring(original_workbook_xml)
    if change != "none":
        for specification in [[("0", "+009"), ("0007", "0")], [("2", "0")]]:
            container = etree.SubElement(root, f"{{{main}}}bookViews")
            for tab, first in specification:
                etree.SubElement(container, f"{{{main}}}workbookView", activeTab=tab, firstSheet=first)
    authored = []
    for container_index, container in enumerate(root):
        if container.tag != f"{{{main}}}bookViews":
            continue
        items = []
        for view_index, view in enumerate(container):
            fields = []
            for key, raw in view.attrib.items():
                if key not in ("activeTab", "firstSheet") or int(raw) < 1:
                    continue
                sign = "+" if raw.startswith("+") else ""
                padding = len(raw) - len(sign) - len(str(int(raw)))
                fields.append(f"({json.dumps(key)}, {json.dumps(sign + '0' * padding + str(int(raw) + 1))})")
            if fields:
                order = ", ".join(json.dumps(name) for name in view.attrib)
                items.append(f"({view_index}, &[{order}], &[{', '.join(fields)}])")
        if items:
            authored.append(f"({container_index}, &[{', '.join(items)}])")
    expected = case["expected"]
    assert bool(authored) == (change != "none")
    metadata_checks.append(f"check_metadata({json.dumps(change)}, {str(expected).lower()}, {candidate}, {model_xml(root, {})}, &[{', '.join(authored)}]);")
checks += "\n" + "\n".join(metadata_checks)
metadata_cursor = base / "🧬️schema/📘️workbook-selection/append-metadata.rs"
metadata_match = base / "🧬️schema/🔺️diff/worksheet-append-metadata-match.rs"
metadata_spelling = (base / "🧬️schema/🗣️vocabulary/📑️sheet-metadata/🦀️.rs").read_text()
support += f"\nextern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;\n#[path = {json.dumps(str(metadata_cursor), ensure_ascii=False)}] mod append_metadata;\n"
support += f"\n#[path = {json.dumps(str(metadata_match), ensure_ascii=False)}] mod worksheet_append_metadata_match;\n"
support += "\npub mod sheet_metadata {\n" + piece(metadata_spelling, "/// 🔢 Preserves the authored decimal spelling", "/// ➖️ Rebases") + "\n}\n"

support += r'''

fn check_proof(
    change: &str,
    accepted: bool,
    mut diff: XlsxDiff,
    root: XmlNode,
    workbook_xml: &[&str],
    opc_overrides: &[&str],
    workbook_ids: &[&str],
    workbook_target: &str,
) {
    let parts = workbook_xml.iter().map(|name| PartRow {
        path: (*name).into(),
        content_type: String::new(),
        document: if *name == "xl/workbook.xml" { XmlDocument { root: Some(root.clone()), ..Default::default() } } else { Default::default() },
    }).collect();
    let rows = workbook_ids.iter().map(|id| RelationshipRow {
        id: (*id).into(), target: String::new(), rel_type: String::new(), target_mode: OpcTargetMode::Internal,
    }).collect();
    let mut original = XlsxSnapshot { xml_parts: parts, opc: OpcPackage {
        relationships: OfficeRelationshipOwners(vec![("xl/workbook.xml".into(), rows)]),
        content_types: ContentTypes { defaults: Vec::new(), overrides: opc_overrides.iter().map(|name| ((*name).into(), String::new())).collect() },
        ..Default::default()
    }};
    original.opc.relationships.0.insert(0, (String::new(), vec![RelationshipRow {
        id: "rId1".into(), rel_type: REL_TYPE_OFFICE_DOCUMENT.into(), target: workbook_target.into(), target_mode: OpcTargetMode::Internal,
    }]));
    let workbook_part = original.xml_parts.iter().position(|part| part.path == "xl/workbook.xml").unwrap();
    match change {
        "append" | "staleMetadata" => {},
        "relocatedEntry" | "duplicateTitle" => {
            let document = diff.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
            let XmlNodeDiff::Element(workbook) = document.root.as_mut().unwrap();
            let XmlNodeDiff::Element(sheets) = &mut workbook.children.as_mut().unwrap().modified[0].diff;
            let entry = &mut sheets.children.as_mut().unwrap().added[0];
            if change == "relocatedEntry" {
                entry.index = 0;
            } else {
                let XmlNode::Element { attrs, .. } = &mut entry.item else { panic!("worksheet entry") };
                attrs[0].value = "ORIGINAL".into();
            }
        },
        "occupiedPath" => original.opc.parts.push(PartRow {
            path: "XL/WORKSHEETS/SHEET2.XML".into(), content_type: String::new(), document: Default::default(),
        }),
        _ => panic!("unknown structural proof case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_append_preflight::WorksheetAppendStructuralCursor::default();
        assert_eq!(cursor.advance(&original, workbook_part, &diff, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| match cursor.advance(&original, workbook_part, &diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("worksheet structural proof did not settle");
        assert_eq!(actual.is_some(), accepted, "{change} grant {grant}");
        if let Some(proof) = actual {
            assert!(proof.matches(&original, workbook_part, &diff));
            assert!(!proof.matches(&original, workbook_part, &XlsxDiff { opc: None, xml_parts: None }));
            assert_eq!(proof.inventory().part_ordinal, 2);
            assert_eq!(proof.roster().sheet_count, 1);
        }
    }
}

'''
support += r'''
extern crate self as semio_framework_value;
extern crate self as semio_s_artifact_stdio_xlsx_base_workbook_selection;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetirementDemand { pub copy_bytes: usize, pub depth: usize, pub capacity_bytes: usize, pub release_bytes: usize }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize, pub released_bytes: usize }
impl RetainedCloneProgress {
    pub fn saturating_add(self, other: Self) -> Self { Self { copied_items: self.copied_items.saturating_add(other.copied_items), copied_bytes: self.copied_bytes.saturating_add(other.copied_bytes), retained_capacity_bytes: self.retained_capacity_bytes.saturating_add(other.retained_capacity_bytes), released_bytes: self.released_bytes.saturating_add(other.released_bytes) } }
}
#[derive(Debug)]
pub struct ValueError(&'static str);
pub enum ValueRefusalKind { InvalidValue }
impl ValueError {
    pub fn invariant(message: &'static str) -> Self { Self(message) }
    pub fn literal(_: ValueRefusalKind, message: &'static str) -> Self { Self(message) }
    pub fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
    pub fn retained_progress(&self) -> RetainedCloneProgress { Default::default() }
}
pub struct RetainedWorkOutcome<T> { pub result: Result<T, ValueError>, pub work: u64 }
pub struct RetainedAllocationEffect<'a> {
    turn: u64, budget: u64, spent: u64, grant: RetirementDemand, marker: std::marker::PhantomData<&'a ()>,
}
impl RetainedAllocationEffect<'_> {
    pub fn work_source_turn(&self) -> Option<SourceTurn> { Some(SourceTurn(self.turn)) }
    pub fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.budget - self.spent) }
    pub fn performed_work(&self) -> u64 { self.spent }
    pub fn grant(&self) -> RetirementDemand { self.grant }
    pub fn actual(&mut self) {}
    pub fn invocation(&self) -> Option<Invocation> { None }
    pub fn performed(&mut self, work: u64) -> Result<bool, ValueError> {
        if work > self.remaining_work_units()? { return Ok(false); }
        self.spent += work;
        Ok(true)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SourceTurn(u64);
impl SourceTurn { pub fn issuer(&self) -> u64 { self.0 } }

mod native_decoding {
    pub fn allocate_empty_vec(bytes: usize, _: ()) -> Result<Vec<u8>, crate::ValueError> {
        Ok(Vec::with_capacity(bytes))
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OriginalEffectCallbackMode { Receive, Recover }
pub type OriginalEffectInvocationIdentity = u64;
#[derive(Clone, Copy)]
pub struct Invocation { mode: OriginalEffectCallbackMode, turn: u64 }
impl Invocation {
    pub fn mode(self) -> OriginalEffectCallbackMode { self.mode }
    pub fn source_turn(self) -> Option<SourceTurn> { Some(SourceTurn(self.turn)) }
    pub fn identity(self) -> u64 { self.turn }
}
pub struct ProjectionOutcome<T> { pub result: Result<T, ValueError>, pub work: u128 }


pub type OriginalRetirementFailure = ValueError;
pub struct RetainedOwnedProjection<T> { identity: (u64, usize, usize, usize), value: T }
impl<T> RetainedOwnedProjection<T> {
    pub fn borrow(&self) -> Result<RetainedCloneRef<'_, T>, ValueError> { Ok(RetainedCloneRef::new(&self.value)) }
    pub fn matches_source(&self, source: RetainedCloneRef<'_, T>) -> bool { self.identity == source.reference_identity() }
}
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
impl RetainedCloneStep {
    pub fn progress(&self) -> RetainedCloneProgress {
        match self { Self::Progress(p) | Self::Complete(p) => *p }
    }
}

pub struct OriginalEffectReply<'a, T, E>(&'a mut Option<Result<T, E>>);
pub struct OriginalEffectReplyComplete<'a, T, E>(std::marker::PhantomData<&'a mut Option<Result<T, E>>>);
impl<'a, T, E> OriginalEffectReply<'a, T, E> {
    pub fn borrow(slot: &'a mut Option<Result<T, E>>) -> Result<Self, ValueError> { Ok(Self(slot)) }
    pub fn complete(self, result: Result<T, E>) -> OriginalEffectReplyComplete<'a, T, E> {
        *self.0 = Some(result);
        OriginalEffectReplyComplete(std::marker::PhantomData)
    }
}

pub struct RetainedOwnedProjectionAdmission<T> {
    identity: Option<(u64, usize, usize, usize)>,
    marker: std::marker::PhantomData<T>,
}
impl<T> RetainedOwnedProjectionAdmission<T> {
    pub fn vacant() -> Self { Self { identity: None, marker: std::marker::PhantomData } }
    pub fn terminal_is_empty(&self) -> bool { self.identity.is_none() }
    pub fn demand(&self, _: RetainedCloneRef<'_, T>) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes: 32, depth: 1, ..Default::default() })
    }
    pub fn work_demand(&self, _: RetainedCloneRef<'_, T>) -> Result<u64, ValueError> { Ok(2) }
    pub fn admit<'r>(
        &mut self, source: RetainedCloneRef<'_, T>, effect: &mut RetainedAllocationEffect<'_>,
        reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>,
    ) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        let demand = self.demand(source)?;
        if !self.terminal_is_empty() || !retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(2)? {
            return Err(ValueError("unfunded model admission"));
        }
        self.identity = Some(source.reference_identity());
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
        }))))
    }
}
mod retained_clone {
    pub type OriginalSourceTurnIssuerIdentity = u64;
    pub use crate::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity, OriginalEffectReply, OriginalEffectReplyComplete, RetainedOwnedProjection, RetainedOwnedProjectionAdmission};
    pub struct RetainedCloneRef<'a, T>(&'a T);
    impl<T> Clone for RetainedCloneRef<'_, T> { fn clone(&self) -> Self { *self } }
    impl<T> Copy for RetainedCloneRef<'_, T> {}
    impl<'a, T> RetainedCloneRef<'a, T> {
        pub fn new(value: &'a T) -> Self { Self(value) }
        pub fn get(&self) -> &'a T { self.0 }
        pub fn source_identity(&self) -> u64 { 1 }

        pub fn projection_demand<U>() -> super::RetirementDemand { super::RetirementDemand { copy_bytes: 8, depth: 1, ..Default::default() } }
        pub fn projection_work_demand(work: u64) -> Result<u64, super::ValueError> { Ok(work + 5) }
        pub fn try_project<U>(&self, _: usize, read: impl FnOnce(&'a T) -> Result<&'a U, super::ValueError>)
            -> Result<RetainedCloneRef<'a, U>, super::ValueError> {
            read(self.get()).map(RetainedCloneRef::new)
        }
        pub fn project_paid<U>(
            &self, _: usize, _: u64, work: u64, grant: super::RetirementDemand,
            read: impl FnOnce(&'a T) -> super::RetainedWorkOutcome<&'a U>,
        ) -> super::ProjectionOutcome<Option<(RetainedCloneRef<'a, U>, super::RetainedCloneProgress)>> {
            let demand = Self::projection_demand::<U>();
            assert!(retained_clone_grant_admits(grant, demand));
            let read = read(self.get());
            assert_eq!(read.work, 1);
            let result = read.result.map(|reference| Some((RetainedCloneRef::new(reference), super::RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            })));
            super::ProjectionOutcome { result, work: u128::from(work) }
        }

        pub fn reference_identity(&self) -> (u64, usize, usize, usize) {
            (1, std::ptr::from_ref(self.0) as usize, 0, 0)
        }
    }
    pub fn retained_clone_grant_admits(grant: super::RetirementDemand, demand: super::RetirementDemand) -> bool {
        grant.copy_bytes >= demand.copy_bytes && grant.depth >= demand.depth && grant.capacity_bytes >= demand.capacity_bytes && grant.release_bytes >= demand.release_bytes
    }
}
use retained_worksheet_append::{RetainedWorksheetAppendPreflight, RetainedWorksheetAppendProof};
use worksheet_append_layout::WorksheetAppendPartLayoutPreflight;
pub use worksheet_append_lanes::{WorksheetAppendLane, WorksheetAppendProjection};
pub use retained_append_driver::WorksheetAppendSourcePreflight;
pub use retained_clone::RetainedCloneRef;

fn retained_append_case(case: &str, expected: &str, original: &XlsxSnapshot, index: usize, diff: &XlsxDiff) {
    use retained_clone::RetainedCloneRef as Ref;
    use workbook_source::fixture_part;
    let original_ref = Ref::new(original);
    let diff_ref = Ref::new(diff);
    let part = &original.xml_parts[index];
    let root = part.document.root.as_ref().unwrap();
    let workbook = fixture_part(index, Ref::new(part), Ref::new(root), 7);
    let effect = |turn, budget, grant| RetainedAllocationEffect {
        turn, budget, grant, spent: 0, marker: std::marker::PhantomData,
    };
    let grant = |_: usize| RetirementDemand { copy_bytes: usize::MAX, depth: usize::MAX, capacity_bytes: usize::MAX, release_bytes: usize::MAX };
    let mut allocation = effect(7, 1, grant(0));
    let mut pending = None;
    let born = RetainedWorksheetAppendPreflight::receive(original_ref, diff_ref, &workbook, &mut pending, &mut allocation);
    assert_eq!(born.work, 1);
    assert!(born.result.unwrap().is_some());
    let owner = pending.as_mut().unwrap();
    let other_source = XlsxSnapshot { xml_parts: vec![], opc: Default::default() };
    let other_diff = XlsxDiff { opc: None, xml_parts: None };
    let other_root = root.clone();
    let other_part = PartRow { path: part.path.clone(), content_type: String::new(), document: Default::default() };
    let wrong_workbook = fixture_part(index, Ref::new(&other_part), Ref::new(root), 7);
    let wrong_root = fixture_part(index, Ref::new(part), Ref::new(&other_root), 7);
    let mut admission = effect(if case == "differentIssuer" { 8 } else { 7 }, 1,
        if case == "unfundedAdvance" { Default::default() } else { grant(0) });
    let outcome = owner.advance(
        if case == "differentOriginal" { Ref::new(&other_source) } else { original_ref },
        if case == "differentCandidate" { Ref::new(&other_diff) } else { diff_ref },
        match case { "differentWorkbook" => &wrong_workbook, "differentRoot" => &wrong_root, _ => &workbook },
        1, &mut admission,
    );
    let observed = match case {
        "matchingWorkbook" => {
            assert_eq!(outcome.work, 1);
            let mut proof = outcome.result.unwrap().0;
            for step in 0..4096 {
                if proof.is_some() { break; }
                let maximum = [1, 7, 256][step % 3];
                let demand = owner.quote(maximum);
                let mut turn = effect(7, demand.1, demand.0);
                let next = owner.advance(original_ref, diff_ref, &workbook, maximum, &mut turn);
                assert!(next.work <= demand.1 && next.work > 0);
                proof = next.result.unwrap().0;
            }
            let finished = proof.unwrap();
            assert!(finished.matches(original_ref, diff_ref, &workbook, &allocation));
            assert!(!finished.matches(original_ref, Ref::new(&other_diff), &workbook, &allocation));
            assert!(!finished.matches(original_ref, diff_ref, &workbook, &effect(8, 0, grant(0))));
            assert!(!finished.matches(original_ref, diff_ref, &wrong_root, &allocation));
            assert_eq!(finished.inventory().part_ordinal, 2);
            let shape = diff.worksheet_insert_shape().unwrap();
            let inventory = finished.inventory();
            assert_eq!(inventory.part_insert_index, shape.part.index);
            assert_eq!(inventory.relationship_insert_index, shape.relationship.index);
            assert_eq!(inventory.override_insert_index, shape.override_entry.index);

            for lane in WorksheetAppendLane::ALL {
                let (demand, work) = lane.quote().unwrap();
                let size = finished.with_quote_lane(original_ref, diff_ref, &workbook, lane, |projection| match projection {
                    WorksheetAppendProjection::Workbook(source) => Ok(std::mem::size_of_val(source.get())),
                    WorksheetAppendProjection::Part(source) => Ok(std::mem::size_of_val(source.get())),
                    WorksheetAppendProjection::Relationship(source) => Ok(std::mem::size_of_val(source.get())),
                    WorksheetAppendProjection::ContentType(source) => Ok(std::mem::size_of_val(source.get())),
                });
                assert!(size.unwrap() > 0);
                assert!(finished.with_quote_lane(original_ref, Ref::new(&other_diff), &workbook, lane, |_| Ok(())).is_err());
                let mut empty = effect(7, 0, demand);
                let refused = finished.project_lane(original_ref, diff_ref, &workbook, lane, &mut empty);
                assert!(refused.result.unwrap().is_none() && refused.work == 0);
                let mut foreign = effect(8, work, demand);
                let refused = finished.project_lane(original_ref, diff_ref, &workbook, lane, &mut foreign);
                assert!(refused.result.is_err() && refused.work == 0);
                let mut selected = effect(7, work, demand);
                let result = finished.project_lane(original_ref, diff_ref, &workbook, lane, &mut selected);
                assert_eq!(result.work, work);
                let (projection, receipt) = result.result.unwrap().unwrap();
                assert_eq!(receipt.copied_bytes, demand.copy_bytes);
                match (lane, projection) {
                    (WorksheetAppendLane::Workbook, WorksheetAppendProjection::Workbook(source)) => {
                        let document = diff.xml_parts.as_ref().unwrap().modified[0].patch.document.as_ref().unwrap();
                        assert!(std::ptr::eq(source.get(), document));
                    }
                    (WorksheetAppendLane::Part, WorksheetAppendProjection::Part(source)) => assert!(std::ptr::eq(source.get(), &shape.part.row)),
                    (WorksheetAppendLane::Relationship, WorksheetAppendProjection::Relationship(source)) => assert!(std::ptr::eq(source.get(), &shape.relationship.row)),
                    (WorksheetAppendLane::ContentType, WorksheetAppendProjection::ContentType(source)) => assert!(std::ptr::eq(source.get(), &shape.override_entry.row)),
                    _ => panic!("a different worksheet lane was projected"),
                }
            }


            let mut original_preflight = retained_append_driver::WorksheetAppendSourcePreflight::default();
            let start = original_preflight.quote(original_ref, 8).unwrap();
            let mut turn = effect(7, start.1, start.0);
            let first = original_preflight.advance(original_ref, diff_ref, 8, &mut turn);
            assert_eq!(first.work, start.1);
            assert!(first.result.unwrap().0.is_none());
            let mut checked = None;
            for step in 0..4096 {
                let maximum = [0, 3, 12, 80][step % 4];
                let (demand, work) = original_preflight.quote(original_ref, maximum).unwrap();
                let mut turn = effect(7, work, demand);
                let refused = original_preflight.advance(original_ref, Ref::new(&other_diff), maximum, &mut turn);
                assert!(refused.result.is_err() && refused.work == 0);
                let next = original_preflight.advance(original_ref, diff_ref, maximum, &mut turn);
                assert!(next.work <= work && next.work <= maximum as u64);
                if let Some(certificate) = next.result.unwrap().0 {
                    checked = Some(certificate);
                    break;
                }
            }

            let certificate = checked.unwrap();
            assert!(certificate.matches(original_ref, diff_ref, &workbook, &allocation));
            for lane in WorksheetAppendLane::ALL {
                let (demand, work) = original_preflight.lane_quote(original_ref, diff_ref, &certificate, lane).unwrap();
                let mut turn = effect(7, work, demand);
                let projection = original_preflight.project_lane(original_ref, diff_ref, &certificate, lane, &mut turn);
                assert_eq!(projection.work, work);
                let (_, receipt) = projection.result.unwrap().unwrap();
                assert_eq!(receipt.copied_bytes, demand.copy_bytes);
                assert!(original_preflight.lane_quote(original_ref, Ref::new(&other_diff), &certificate, lane).is_err());
            }


            let mut retained = RetainedOwnedProjectionAdmission::vacant();
            let (demand, work) = original_preflight.inserted_part_admission_quote(original_ref, diff_ref, &certificate, &retained).unwrap();
            let mut reply = None;
            let mut unspent = effect(7, work - 1, demand);
            drop(original_preflight.admit_inserted_part_into(original_ref, diff_ref, &certificate, &mut retained, &mut unspent, OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());
            assert!(matches!(reply.take().unwrap(), Ok(RetainedCloneStep::Progress(_))));
            assert!(retained.terminal_is_empty() && unspent.performed_work() == 0);
            let mut turn = effect(7, work, demand);
            drop(original_preflight.admit_inserted_part_into(original_ref, diff_ref, &certificate, &mut retained, &mut turn, OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());
            assert_eq!(turn.performed_work(), work);
            assert!(matches!(reply.take().unwrap(), Ok(RetainedCloneStep::Complete(p)) if p.copied_bytes == demand.copy_bytes));
            assert_eq!(retained.identity, Some(Ref::new(&shape.part.row).reference_identity()));
            assert!(original_preflight.inserted_part_admission_quote(original_ref, diff_ref, &certificate, &retained).is_err());

            let stable_part = RetainedOwnedProjection { identity: retained.identity.unwrap(), value: shape.part.row.clone() };
            let mut clone = protocol::RetainedFieldPreparation::default();
            let (demand, work) = original_preflight.inserted_part_preparation_quote(
                original_ref, diff_ref, &certificate, &stable_part, &clone, 8192, 8,
            ).unwrap();
            let mut turn = effect(7, work, demand);
            let mut reply = None;
            drop(original_preflight.prepare_inserted_part_into(original_ref, diff_ref, &certificate, &stable_part, &mut clone, 8192, 8, &mut turn, OriginalEffectReply::borrow(&mut reply).unwrap(), false).unwrap());
            assert!(matches!(reply.take().unwrap(), Ok(RetainedCloneStep::Complete(_))));
            assert_eq!(clone.value.as_ref().unwrap().path, shape.part.row.path);
            assert_eq!(turn.performed_work(), work);
            let foreign = RetainedOwnedProjection { identity: diff_ref.reference_identity(), value: shape.part.row.clone() };
            assert!(original_preflight.inserted_part_preparation_quote(original_ref, diff_ref, &certificate, &foreign, &clone, 8192, 8).is_err());


            for (change, expected) in __LAYOUT_CASES__ {
                let mut post = XlsxSnapshot { xml_parts: original.xml_parts.clone(), opc: OpcPackage::default() };
                match change {
                    "same" => {}
                    "changedPath" => post.xml_parts[index].path.make_ascii_uppercase(),
                    "changedContentType" => post.xml_parts[index].content_type = "application/xml".into(),
                    "reordered" => post.xml_parts.swap(0, 1),
                    "missing" => { post.xml_parts.pop(); }
                    "extra" => { post.xml_parts.push(post.xml_parts[0].clone()); }
                    _ => panic!("unknown part layout case"),
                }
                let post_ref = Ref::new(&post);
                let mut layout = None;
                let demand = WorksheetAppendPartLayoutPreflight::birth_demand();
                let mut foreign_turn = effect(8, 1, demand);
                let rejected = WorksheetAppendPartLayoutPreflight::receive(
                    original_ref, diff_ref, post_ref, &original_preflight, &certificate, &mut layout, &mut foreign_turn,
                );
                assert!(rejected.result.is_err() && rejected.work == 0 && layout.is_none());
                let mut admission = effect(7, 1, demand);
                let birth = WorksheetAppendPartLayoutPreflight::receive(
                    original_ref, diff_ref, post_ref, &original_preflight, &certificate, &mut layout, &mut admission,
                );
                let permitted = birth.result.is_ok();
                let result = if permitted {
                    let owner = layout.as_mut().unwrap();
                    let mut completely_unfunded = effect(7, 0, grant(0));
                    assert_eq!(owner.advance(original_ref, diff_ref, post_ref, 7, &mut completely_unfunded).work, 0);
                    let other_post = XlsxSnapshot { xml_parts: post.xml_parts.clone(), opc: OpcPackage::default() };
                    let rejected = owner.advance(original_ref, diff_ref, Ref::new(&other_post), 7, &mut completely_unfunded);
                    assert!(rejected.result.is_err() && rejected.work == 0);
                    (0..4096).find_map(|step| {
                        let maximum = [1, 7, 256][step % 3];
                        let (demand, work) = owner.quote(maximum);
                        let mut turn = effect(7, work, demand);
                        let outcome = owner.advance(original_ref, diff_ref, post_ref, maximum, &mut turn);
                        assert_eq!(outcome.work, work);
                        match outcome.result {
                            Ok((Some(layout), _)) => {
                                assert!(layout.matches(original_ref, diff_ref, post_ref, &turn));
                                assert!(!layout.matches(original_ref, diff_ref, Ref::new(&other_post), &turn));
                                assert_eq!(layout.original_workbook(), index);
                                assert_eq!(layout.inserted_part(), shape.part.index);
                                let mut after = original.xml_parts.iter().map(|part| part.path.as_str()).collect::<Vec<_>>();
                                after.insert(shape.part.index, &shape.part.row.path);
                                assert_eq!(after[layout.candidate_workbook()], "xl/workbook.xml");
                                Some(true)
                            }
                            Ok((None, _)) => None,
                            Err(_) => Some(false),
                        }
                    }).expect("part layout check did not settle")
                } else { false };
                assert_eq!(result, expected, "{change}");
                if layout.is_some() {
                    let mut retirement = effect(7, 1, WorksheetAppendPartLayoutPreflight::retire_demand());
                    let result = WorksheetAppendPartLayoutPreflight::retire(&mut layout, &mut retirement);
                    assert!(result.result.unwrap().is_some() && layout.is_none());
                }
            }
            let (demand, work) = original_preflight.retire_quote().unwrap();
            assert!(original_preflight.retire(&mut effect(8, work, demand)).result.is_err());
            assert!(original_preflight.retire(&mut effect(7, 0, demand)).result.unwrap().is_none());
            let mut retired = 0;
            while let Some((demand, work)) = original_preflight.retire_quote() {
                let mut turn = effect(7, work, demand);
                let close = original_preflight.retire(&mut turn);
                assert!(close.work <= work && close.result.unwrap().is_some());
                retired += 1;
            }
            assert_eq!(retired, 2);
            for cancellation in 1..=20 {
                let mut interrupted = retained_append_driver::WorksheetAppendSourcePreflight::default();
                for _ in 0..cancellation {
                    let (quoted, units) = interrupted.quote(original_ref, 20).unwrap();
                    let mut turn = effect(7, 128, grant(0));
                    let action = interrupted.advance(original_ref, diff_ref, 20, &mut turn);
                    assert!(action.work <= units && action.work > 0);
                    assert!(action.result.unwrap().1.copied_bytes <= quoted.copy_bytes);
                }
                let mut turns = 0;
                while let Some((quoted, units)) = interrupted.retire_quote() {
                    let mut turn = effect(7, 128, grant(0));
                    let action = interrupted.retire(&mut turn);
                    assert_eq!(action.work, units);
                    assert!(action.result.unwrap().unwrap().copied_bytes <= quoted.copy_bytes);
                    assert_eq!(interrupted.quote(original_ref, 9).unwrap().1, 0);
                    turns += 1;
                }
                assert!((1..=2).contains(&turns));
            }


            "ready"
        }
        "unfundedAdvance" => {
            assert_eq!(outcome.work, 0);
            assert!(outcome.result.unwrap().0.is_none());
            "waiting"
        }
        "unfundedRetirement" | "cancel" => {
            let demand = if case == "cancel" { RetainedWorksheetAppendPreflight::retire_demand() } else { Default::default() };
            let mut turn = effect(7, 1, demand);
            let closed = RetainedWorksheetAppendPreflight::retire(&mut pending, &mut turn);
            if case == "cancel" {
                assert_eq!(closed.work, 1);
                assert!(closed.result.unwrap().is_some() && pending.is_none());
                "retired"
            } else {
                assert_eq!(closed.work, 0);
                assert!(closed.result.unwrap().is_none() && pending.is_some());
                "waiting"
            }
        }
        _ => {
            assert_eq!(outcome.work, 0);
            assert!(outcome.result.is_err());
            if let Some(selected) = match case { "differentWorkbook" => Some(&wrong_workbook), "differentRoot" => Some(&wrong_root), _ => None } {
                let mut rejected = None;
                let mut turn = effect(7, 1, grant(0));
                assert!(RetainedWorksheetAppendPreflight::receive(original_ref, diff_ref, selected, &mut rejected, &mut turn).result.is_err());
                assert!(rejected.is_none());
            }
            "refused"
        }
    };
    assert_eq!(expected, observed, "{case}");
}
'''

workbook_selection = (base / "🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs").read_text()
store_locator = (base / "🧬️schema/📘️workbook-selection/workbook-source.rs").read_text()
relationship_target = base.parents[4] / "🎒️zip/📦️opc/🔗️relationships/🧭️target/🦀️.rs"
support += f"\n#[path = {json.dumps(str(relationship_target), ensure_ascii=False)}] mod relationship_target;\n"
support += '\npub const REL_TYPE_OFFICE_DOCUMENT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";\n'
support += '\nconst REL_TYPE_OFFICE_DOCUMENT_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument";\n'
support += piece(workbook_selection, "/// 📂 Lends the original path", "/// 📚️ Resumable selection")
part_cursor = workbook_selection.index("pub struct WorksheetPartCursor")
part_doc = workbook_selection.rfind("\n///", 0, part_cursor)
support += workbook_selection[part_doc:]
support += "\nmod workbook_source {\n" + "\n".join(store_locator.splitlines()[1:]) + r'''
    pub fn fixture_part<'a>(index: usize, part: RetainedCloneRef<'a, crate::PartRow>, root: RetainedCloneRef<'a, XmlNode>, issuer: u64) -> WorkbookPart<'a, crate::PartRow> {
        WorkbookPart { index, part, root, issuer }
    }
}
impl workbook_source::WorkbookPartStorage for XlsxSnapshot {
    type Part = PartRow;
    fn opc_package(&self) -> &OpcPackage { &self.opc }
    fn xml_part_at(&self, index: usize) -> Option<&Self::Part> { self.xml_parts.get(index) }
}
impl workbook_source::WorkbookXmlPart for PartRow {
    fn part_path(&self) -> &str { &self.path }
    fn root_element(&self) -> Option<&XmlNode> { self.document.root.as_ref() }
}

'''
retained_source = base / "🧬️schema/🔺️diff/worksheet-append-source.rs"
support += f'\n#[path = {json.dumps(str(retained_source), ensure_ascii=False)}] mod retained_worksheet_append;\n'
driver_source = retained_source.with_name("worksheet-append-driver.rs")
support += f'\n#[path = {json.dumps(str(driver_source), ensure_ascii=False)}] mod retained_append_driver;\n'
lanes_source = retained_source.with_name("worksheet-append-lanes.rs")
support += f'\n#[path = {json.dumps(str(lanes_source), ensure_ascii=False)}] mod worksheet_append_lanes;\n'
part_source = retained_source.with_name("worksheet-append-part.rs")
support += f'\n#[path = {json.dumps(str(part_source), ensure_ascii=False)}] mod worksheet_append_part;\n'
layout_source = retained_source.with_name("worksheet-append-layout.rs")
support += f'\n#[path = {json.dumps(str(layout_source), ensure_ascii=False)}] mod worksheet_append_layout;\n'
retained_cases = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-source.json").read_text())
retained_checks = "\n".join(
    f'retained_append_case({json.dumps(item["case"])}, {json.dumps(item["expected"])}, &original, workbook_part, &diff);'
    for item in retained_cases
)
marker = "for grant in [1, 2, 7, 64] {\n        let mut cursor = worksheet_append_preflight"
support = support.replace(marker, 'if change == "append" {\n' + retained_checks + "\n}\n    " + marker)

proof_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-preflight.json").read_text())
proof_checks = []
for case in proof_fixtures:
    change = case["change"]
    root = etree.fromstring(original_workbook_xml)
    roster = root.find(f"{{{main}}}sheets")
    candidate_title = "Original" if change == "duplicateTitle" else "New"
    candidate_index = 0 if change == "relocatedEntry" else len(roster)
    names = original_xml + original_overrides
    if change == "occupiedPath":
        names.append(part.upper())
    if change == "staleMetadata":
        views = etree.SubElement(root, f"{{{main}}}bookViews")
        etree.SubElement(views, f"{{{main}}}workbookView", activeTab="0007")
    stale_metadata = any(
        int(view.get(key, 0)) >= len(roster)
        for view in root.findall(f"{{{main}}}bookViews/{{{main}}}workbookView")
        for key in ("activeTab", "firstSheet")
    )
    accepted = (
        candidate_index == len(roster)
        and candidate_title.lower() not in {entry.get("name").lower() for entry in roster}
        and part.lower() not in {name.lstrip("/").lower() for name in names}
        and not stale_metadata
    )
    assert accepted == case["expected"], case
    proof_checks.append(f"check_proof({json.dumps(change)}, {str(accepted).lower()}, {candidate}, {model_xml(root, {})}, {array(original_xml)}, {array(original_overrides)}, {array(original_ids)}, {json.dumps(original_workbook_target)});")
checks += "\n" + "\n".join(proof_checks)
structural_proof = base / "🧬️schema/🔺️diff/worksheet-append-preflight.rs"
support += f"\n#[path = {json.dumps(str(structural_proof), ensure_ascii=False)}] mod worksheet_append_preflight;\n"
support += "\npub use worksheet_append_preflight::{WorksheetAppendStructuralCursor, WorksheetAppendStructuralProof};\n"
support += "\npub use worksheet_append_metadata_match::WorksheetAppendMetadataCursor;\n"
support += "\npub use worksheet_insert_inventory::{WorksheetAppendRoster, WorksheetAppendRosterCursor, WorksheetInsertInventory, WorksheetInsertInventoryCursor};\n"

support += r'''
pub type OpcContentTypeRow = OverrideRow;
pub type OpcRelationship = RelationshipRow;
type OpcContentTypes = ContentTypes;
type ApplyCapability = ();
enum OpcContentTypeList { Defaults, Overrides }
#[derive(Debug)]
pub struct MutationApplyError;
pub struct OpcContentTypeRemoval { id: String, index: usize }
pub struct OpcRelationshipRemoval { id: String, index: usize }
pub struct XlsxXmlPartRemoval { id: String, index: usize }
impl std::fmt::Display for MutationApplyError { fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result { out.write_str("mock mutation error") } }
impl MutationApplyError {
    fn new(_: &str, _: impl Into<String>) -> Self { Self }
    fn under<const N: usize>(self, _: [&str; N]) -> Self { self }
    fn at<const N: usize>(self, _: [&str; N]) -> Self { self }
}
impl OpcContentTypeEntriesDelta {
    fn commit_onto(&self, before: &[OpcContentTypeRow], _: ApplyCapability) -> Result<Vec<OpcContentTypeRow>, MutationApplyError> {
        if let Some(removal) = self.removed.first() {
            if before.get(removal.index).is_none_or(|row| row.name != removal.id) { return Err(MutationApplyError); }
            let mut next = before.to_vec();
            next.remove(removal.index);
            return Ok(next);
        }
        let insertion = &self.inserted[0];
        if insertion.index > before.len() { return Err(MutationApplyError); }
        let mut next = before.to_vec();
        next.insert(insertion.index, insertion.row.clone());
        Ok(next)
    }
}
impl OpcRelationshipsDelta {
    fn commit_onto(&self, before: &[OpcRelationship], _: ApplyCapability) -> Result<Vec<OpcRelationship>, MutationApplyError> {
        if let Some(removal) = self.removed.first() {
            if before.get(removal.index).is_none_or(|row| row.id != removal.id) { return Err(MutationApplyError); }
            let mut next = before.to_vec();
            next.remove(removal.index);
            return Ok(next);
        }
        let insertion = &self.inserted[0];
        if insertion.index > before.len() { return Err(MutationApplyError); }
        let mut next = before.to_vec();
        next.insert(insertion.index, insertion.row.clone());
        Ok(next)
    }
}
impl OfficeRelationshipOwners {
    fn relationships(&self, key: &str) -> Option<&[RelationshipRow]> {
        self.0.iter().find(|(owner, _)| owner == key).map(|(_, rows)| rows.as_slice())
    }
    fn relationships_mut(&mut self, key: &str) -> Option<&mut Vec<RelationshipRow>> {
        self.0.iter_mut().find(|(owner, _)| owner == key).map(|(_, rows)| rows)
    }
}

fn check_opc_staging(
    change: &str, expected: &str, mut diff: XlsxDiff,
    workbook_ids: &[&str], overrides: &[&str], target_part: &str, expected_media: &str, expected_id: &str,
) {
    let extra = PartRow { path: "custom/attachment.dat".into(), content_type: "application/octet-stream".into(), document: Default::default() };
    let relationships = if change == "missingOwnerOnStage" { vec![] } else {
        vec![("xl/workbook.xml".into(), workbook_ids.iter().map(|id| RelationshipRow {
            id: (*id).into(), rel_type: String::new(), target: String::new(), target_mode: OpcTargetMode::Internal,
        }).collect())]
    };
    let mut before = OpcPackage {
        parts: vec![extra], relationships: OfficeRelationshipOwners(relationships),
        content_types: ContentTypes {
            defaults: [("xml".into(), "application/xml".into())].into(),
            overrides: overrides.iter().map(|name| ((*name).into(), String::new())).collect(),
        },
    };
    let package = diff.opc.as_mut().unwrap();
    let pointer = before.parts.as_ptr();
    let defaults = before.content_types.defaults.as_ptr();
    let override_pointer = before.content_types.overrides.as_ptr();
    match change {
        "invalidOverrideIndex" => package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0].index = usize::MAX,
        "invalidRelationshipIndex" => package.relationships.as_mut().unwrap().modified[0].patch.relationships.inserted[0].index = usize::MAX,
        _ => {}
    }
    let status = match package.stage_related_part_change(&before, ()) {
        Ok(Some(mut staged)) => {
            assert_eq!(before.content_types.overrides.as_ptr(), override_pointer);
            if change == "missingOwnerOnSwap" {
                before.relationships.0.clear();
                assert!(staged.swap(&mut before).is_err());
                assert_eq!(before.content_types.overrides.as_ptr(), override_pointer);
                "refused"
            } else {
                let related = before.relationships.relationships("xl/workbook.xml").unwrap().as_ptr();
                staged.swap(&mut before).unwrap();
                let content = before.content_types.overrides.iter().find(|(path, _)| path == target_part).unwrap();
                let linked = before.relationships.relationships("xl/workbook.xml").unwrap().iter().find(|row| row.id == expected_id).unwrap();
                assert_eq!(content.1, expected_media);
                assert_eq!(format!("/xl/{}", linked.target), target_part);
                assert_eq!(before.parts.as_ptr(), pointer);
                assert_eq!(before.content_types.defaults.as_ptr(), defaults);
                staged.swap(&mut before).unwrap();
                assert_eq!(before.relationships.relationships("xl/workbook.xml").unwrap().as_ptr(), related);
                assert_eq!(before.content_types.overrides.as_ptr(), override_pointer);
                "published"
            }
        }
        Ok(None) => "unselected",
        Err(_) => "refused",
    };
    assert_eq!(status, expected, "{change}");
    assert_eq!(before.parts.as_ptr(), pointer);
    assert_eq!(before.content_types.defaults.as_ptr(), defaults);
    assert_eq!(before.content_types.overrides.as_ptr(), override_pointer);
}
'''
support += piece(zip_source, "fn content_type_rows(", "// 🚫️async: E1 pure codec/computation helper", )
first = zip_source.index("fn content_type_entries(")
support += zip_source[first:zip_source.index("// 🚫️async: E1 pure codec/computation helper", first)]
support += piece(zip_source, "pub struct OpcContentTypeChange {", "impl OpcContentTypeEntriesDelta {")
support += piece(zip_source, "pub struct OpcRelatedPartChange", "impl OpcRelationshipsDelta {")
support += "impl OpcDiff {\n" + piece(zip_source, "    /// 🧺 Stages a related part", "    /// 🗂️ Stages an owners-list") + "\n}\n"


stage_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-opc-staging.json").read_text())
stage_checks = []
for case in stage_fixtures:
    change = case["case"]
    expected = case["expected"]
    assert workbook_path == "xl/workbook.xml"
    assert override.get("PartName") == f"/{part}"
    assert candidate_id not in original_ids
    stage_checks.append(
        f"check_opc_staging({json.dumps(change)}, {json.dumps(expected)}, {candidate}, {array(original_ids)}, "
        f"{array(original_overrides)}, {json.dumps(override.get('PartName'))}, {json.dumps(override.get('ContentType'))}, "
        f"{json.dumps(candidate_id)});"
    )
checks += "\n" + "\n".join(stage_checks)

support += r'''
mod protocol { pub type ApplyCapability = ();
    use super::*;
    pub struct RetainedFieldPreparation<T> { pub value: Option<T> }
    impl<T> Default for RetainedFieldPreparation<T> {
        fn default() -> Self { Self { value: None } }
    }
    impl<T: Clone> RetainedFieldPreparation<T> {
        pub fn demand(&self, _: RetainedCloneRef<'_, T>, _: usize, _: u64) -> Result<RetirementDemand, ValueError> {
            Ok(RetirementDemand { copy_bytes: std::mem::size_of::<T>(), depth: 1, ..Default::default() })
        }
        pub fn advance_work_demand(&self, _: RetainedCloneRef<'_, T>, _: usize, _: u64) -> Result<u64, ValueError> { Ok(2) }
        pub fn advance_into<'r>(
            &mut self, source: RetainedCloneRef<'_, T>, body: usize, maximum: u64,
            effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>,
        ) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
            let demand = self.demand(source, body, maximum)?;
            assert!(retained_clone::retained_clone_grant_admits(effect.grant(), demand));
            assert!(effect.performed(2)?);
            self.value = Some(source.get().clone());
            Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))))
        }
        pub fn recover_advance_into<'r>(
            &mut self, _: RetainedCloneRef<'_, T>, _: usize, _: u64,
            _: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>,
        ) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
            Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))
        }
    }

}
type MutationApplyResult<T> = Result<T, MutationApplyError>;
pub type OpcRelationshipOwners = OfficeRelationshipOwners;
type XlsxXmlPartsDelta = XmlPartsDelta;
type XlsxXmlPartModification = WorkbookRow;
type XlsxXmlPartDiff = WorkbookPatch;
type XlsxXmlPart = PartRow;

impl OpcDiff {
    fn stage_single_content_type_edit(&self, _: &OpcContentTypes, _: ApplyCapability) -> MutationApplyResult<Option<OpcContentTypeChange>> { Ok(None) }
    fn stage_existing_relationship_edit(&self, _: &OpcPackage, _: ApplyCapability) -> MutationApplyResult<Option<OpcRelationshipChange<'_>>> { Ok(None) }
    fn stage_relationship_owners(&self, _: &OpcPackage, _: ApplyCapability) -> MutationApplyResult<Option<OfficeRelationshipOwners>> { Ok(None) }
    fn commit_into(&self, _: &mut OpcPackage, _: ApplyCapability) -> MutationApplyResult<()> { Err(MutationApplyError) }
}

impl XlsxXmlPartsDelta {
    fn modification(id: String, patch: XlsxXmlPartDiff) -> Self {
        Self { modified: vec![XlsxXmlPartModification { id, patch }], ..Default::default() }
    }

    fn stage_modifications(&self, base: &[PartRow], _: ApplyCapability) -> MutationApplyResult<Option<Vec<(usize, PartRow)>>> {
        if !self.inserted.is_empty() || !self.moved.is_empty() || !self.removed.is_empty() { return Ok(None); }
        self.modified.iter().map(|edit| {
            let at = base.iter().position(|row| row.path == edit.id).ok_or(MutationApplyError)?;
            let mut workbook = base[at].clone();
            let original = workbook.document.root.as_mut().expect("workbook root");
            let XmlNode::Element { children, .. } = original else { panic!("workbook element") };
            let delta = edit.patch.document.as_ref().and_then(|doc| doc.root.as_ref()).expect("workbook modification");
            let XmlNodeDiff::Element(root) = delta;
            let sheets = &root.children.as_ref().unwrap().modified[0];
            let XmlNode::Element { children: rows, .. } = &mut children[sheets.index] else { panic!("workbook sheet list") };
            let XmlNodeDiff::Element(sheets_diff) = &sheets.diff;
            let edits = sheets_diff.children.as_ref().unwrap();
            if let Some(added) = edits.added.first() { rows.insert(added.index, added.item.clone()); }
            else { rows.remove(edits.removed[0]); }
            Ok((at, workbook))
        }).collect::<Result<Vec<_>, _>>().map(Some)
    }

    fn commit_onto(&self, _: &[PartRow], _: ApplyCapability) -> MutationApplyResult<Vec<PartRow>> { Err(MutationApplyError) }
}

impl XlsxSnapshot {
    fn validate_authority(&self) -> MutationApplyResult<()> {
        for row in &self.xml_parts {

            if row.path == "xl/workbook.xml" {
                let XmlNode::Element { children, .. } = row.document.root.as_ref().unwrap() else { return Err(MutationApplyError); };
                let names = children.iter().find_map(|node| match node {
                    XmlNode::Element { name, children, .. } if name == "sheets" => Some(children),
                    _ => None,
                }).ok_or(MutationApplyError)?;
                let has_new = names.iter().any(|entry| matches!(entry, XmlNode::Element { attrs, .. } if attrs.iter().any(|a| a.name == "name" && a.value == "New")));
                if has_new && !self.xml_parts.iter().any(|part| part.path == "xl/worksheets/sheet2.xml") {
                    return Err(MutationApplyError);
                }
            }

            if row.path.starts_with("xl/worksheets/") && !self.opc.content_types.overrides.iter().any(|(path, _)| path.strip_prefix('/') == Some(row.path.as_str())) {
                return Err(MutationApplyError);
            }
        }
        Ok(())
    }
}

fn refresh_unique_count(_: &PartRow, _: &mut PartRow) {}


fn set_inverse_sheet_child(diff: &mut XlsxDiff, index: usize) {
    let patch = &mut diff.xml_parts.as_mut().unwrap().modified[0].patch;
    let XmlNodeDiff::Element(workbook) = patch.document.as_mut().unwrap().root.as_mut().unwrap();
    let XmlNodeDiff::Element(sheets) = &mut workbook.children.as_mut().unwrap().modified[0].diff;
    let entries = sheets.children.as_mut().unwrap();
    entries.added.clear();
    entries.removed.clear();
    entries.removed.push(index);
}
fn check_xml_append(
    mut diff: XlsxDiff, placement: &str, rollback: bool, root: XmlNode,
    workbook_ids: &[&str], overrides: &[&str], target_part: &str,
) {
    let path = "xl/worksheets/sheet1.xml";
    let parts = vec![
        PartRow { path: path.into(), content_type: WORKSHEET_CONTENT_TYPE.into(), document: Default::default() },
        PartRow { path: "xl/workbook.xml".into(), content_type: String::new(), document: XmlDocument { root: Some(root), ..Default::default() } },
    ];
    let mut snapshot = XlsxSnapshot { xml_parts: parts, opc: OpcPackage {
        parts: vec![PartRow { path: "custom/attachment.dat".into(), content_type: String::new(), document: Default::default() }],
        relationships: OfficeRelationshipOwners(vec![("xl/workbook.xml".into(), workbook_ids.iter().map(|id| RelationshipRow {
            id: (*id).into(), rel_type: String::new(), target: String::new(), target_mode: OpcTargetMode::Internal,
        }).collect())]),
        content_types: ContentTypes {
            defaults: [("xml".into(), "application/xml".into())].into(),
            overrides: overrides.iter().map(|name| ((*name).into(), String::new())).collect(),
        },
    }};
    let addition = &mut diff.xml_parts.as_mut().unwrap().inserted[0];
    addition.index = match placement { "beforeWorkbook" => 0, "atWorkbook" => 1, "afterWorkbook" => 2, _ => panic!("unknown placement") };
    let addition_index = addition.index;
    if rollback { addition.row.path.push_str(".broken"); }
    let old_xml = snapshot.xml_parts[0].path.as_ptr();
    let old_blob = snapshot.opc.parts[0].path.as_ptr();
    let old_book = snapshot.xml_parts[1].path.as_ptr();
    let content_types = snapshot.opc.content_types.overrides.as_ptr();
    let relation_rows = snapshot.opc.relationships.relationships("xl/workbook.xml").unwrap().as_ptr();
    let status = diff.apply(&mut snapshot, ());
    assert_eq!(status.is_err(), rollback, "{placement}");
    assert_eq!(snapshot.xml_parts.iter().find(|row| row.path == path).unwrap().path.as_ptr(), old_xml);
    assert_eq!(snapshot.opc.parts[0].path.as_ptr(), old_blob);
    let workbook_index = if !rollback && addition_index <= 1 { 2 } else { 1 };
    let workbook = &snapshot.xml_parts[workbook_index];
    assert_eq!(workbook.path, "xl/workbook.xml");
    if rollback {
        assert_eq!(snapshot.xml_parts.len(), 2);
        assert_eq!(workbook.path.as_ptr(), old_book);
        assert_eq!(snapshot.opc.content_types.overrides.as_ptr(), content_types);
        assert_eq!(snapshot.opc.relationships.relationships("xl/workbook.xml").unwrap().as_ptr(), relation_rows);
    } else {
        assert_eq!(snapshot.xml_parts.len(), 3);
        assert_eq!(snapshot.xml_parts[addition_index].path, target_part);
        let XmlNode::Element { children, .. } = workbook.document.root.as_ref().unwrap() else { panic!("workbook type") };
        let XmlNode::Element { children: sheets, .. } = &children[diff.worksheet_insert_shape().unwrap().sheets_child] else { panic!("sheets type") };
        assert_eq!(sheets.len(), 2);
        let XmlNode::Element { attrs, .. } = &sheets[1] else { panic!("worksheet type") };
        assert_eq!(attrs[0].value, "New");

        let package = diff.opc.as_mut().unwrap();
        let types = package.content_types.as_mut().unwrap().overrides.as_mut().unwrap();
        let insert = types.inserted.pop().unwrap();
        types.removed.push(OpcContentTypeRemoval { id: insert.row.name, index: insert.index });
        let edges = &mut package.relationships.as_mut().unwrap().modified[0].patch.relationships;
        let insert = edges.inserted.pop().unwrap();
        edges.removed.push(OpcRelationshipRemoval { id: insert.row.id, index: insert.index });
        let parts = diff.xml_parts.as_mut().unwrap();
        let insert = parts.inserted.pop().unwrap();
        parts.removed.push(XlsxXmlPartRemoval { id: insert.row.path, index: insert.index });
        set_inverse_sheet_child(&mut diff, 0);
        let visible_worksheet = snapshot.xml_parts[addition_index].path.as_ptr();
        let visible_workbook = snapshot.xml_parts[workbook_index].path.as_ptr();
        assert!(diff.apply(&mut snapshot, ()).is_err());
        assert_eq!(snapshot.xml_parts[addition_index].path.as_ptr(), visible_worksheet);
        assert_eq!(snapshot.xml_parts[workbook_index].path.as_ptr(), visible_workbook);
        set_inverse_sheet_child(&mut diff, 1);
        diff.apply(&mut snapshot, ()).unwrap();
        assert_eq!(snapshot.xml_parts.len(), 2);
        assert_eq!(snapshot.xml_parts[0].path.as_ptr(), old_xml);
        assert_eq!(snapshot.xml_parts[1].path, "xl/workbook.xml");
        assert_eq!(snapshot.opc.parts[0].path.as_ptr(), old_blob);
        assert!(snapshot.opc.content_types.overrides.iter().all(|(name, _)| name.strip_prefix('/') != Some(target_part)));

    }
}
'''

xml_placements = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-placement.json").read_text())
xml_root = model_xml(etree.fromstring(original_workbook_xml), {})
xml_checks = []
for case in xml_placements:
    placement = case["placement"]
    rollback = case["rollback"]
    if not rollback:
        assert [node.get("name") for node in sheets] == ["Original", "New"]
    xml_checks.append(
        f"check_xml_append({candidate}, {json.dumps(placement)}, {str(rollback).lower()}, {xml_root}, "
        f"{array(original_ids)}, {array(original_overrides)}, {json.dumps(part)});"
    )
checks += "\n" + "\n".join(xml_checks)
support += piece(xlsx_source, "enum OpcChange<'a> {", "impl protocol::ColdMutationDiff<XlsxSnapshot>")
cold = xlsx_source.index("impl protocol::ColdMutationDiff<XlsxSnapshot>")
start = xlsx_source.index("    fn apply(&self,", cold)
end = xlsx_source.index("//#endregion", start)
support += "\nimpl XlsxDiff {\n" + xlsx_source[start:end]


layout_fixtures = json.loads((base / "🧬️schema/🔺️diff/worksheet-append-post-layout.json").read_text())
with zipfile.ZipFile(io.BytesIO(before_bytes.getvalue())) as archive:
    declarations = etree.fromstring(archive.read("[Content_Types].xml"))
    media = {row.get("PartName", "").lstrip("/"): row.get("ContentType") for row in declarations if row.get("PartName")}
    layout = [(name, media.get(name, "application/xml")) for name in archive.namelist() if name in original_xml]
assert len(layout) == len(original_xml)
layout_cases = []
for case in layout_fixtures:
    change = case["change"]
    candidate_table = layout.copy()
    at = next(i for i, (path, _) in enumerate(layout) if path == workbook_path)
    if change == "changedPath":
        candidate_table[at] = (layout[at][0].upper(), layout[at][1])
    elif change == "changedContentType":
        candidate_table[at] = (layout[at][0], "application/xml")
    elif change == "reordered":
        candidate_table[:2] = candidate_table[:2][::-1]
    elif change == "missing":
        candidate_table.pop()
    elif change == "extra":
        candidate_table.append(layout[0])
    expected = candidate_table == layout
    assert expected == case["expected"], case
    layout_cases.append(f"({json.dumps(change)}, {str(expected).lower()})")
support = support.replace("__LAYOUT_CASES__", "[" + ", ".join(layout_cases) + "]")

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "probe.rs"
    path.write_text(support + r'''

fn check_link(change: &str, expected: Option<usize>, mut diff: XlsxDiff) {
    let package = diff.opc.as_mut().unwrap();
    let owner = &mut package.relationships.as_mut().unwrap().modified[0];
    let override_name = &mut package.content_types.as_mut().unwrap().overrides.as_mut().unwrap().inserted[0].row.name;
    let xml_parts = diff.xml_parts.as_mut().unwrap();
    let part_path = &mut xml_parts.inserted[0].row.path;
    let workbook_path = &mut xml_parts.modified[0].id;
    let target = &mut owner.patch.relationships.inserted[0].row.target;
    match change {
        "none" => {},
        "owner" => owner.id.push_str(".other"),
        "absoluteTarget" => target.insert(0, '/'),
        "dotTarget" => target.insert_str(0, "./"),
        "zeroOrdinal" => *target = "worksheets/sheet02.xml".into(),
        "partPath" => part_path.push_str(".other"),
        "overrideName" => *override_name = part_path.clone(),
        "rootWorkbook" | "longParent" => {
            let parent = if change == "rootWorkbook" { String::new() } else { format!("{}/", "é".repeat(4096)) };
            *workbook_path = format!("{parent}workbook.xml");
            owner.id.clone_from(workbook_path);
            *part_path = format!("{parent}{target}");
            *override_name = format!("/{part_path}");
        }
        _ => panic!("unknown link case {change}"),
    }
    for grant in [1, 2, 7, 64] {
        let mut cursor = worksheet_insert_link::WorksheetInsertLinkCursor::default();
        assert_eq!(cursor.advance(&diff, 0), Ok((0, None)));
        let actual = (0..100_000).find_map(|_| match cursor.advance(&diff, grant) {
            Ok((used, selected)) => {
                assert!(used <= grant);
                selected.map(Some)
            }
            Err(_) => Some(None),
        }).expect("link validation did not settle");
        assert_eq!(actual, expected, "{change} grant {grant}");
        if let Some(ordinal) = actual {
            assert_eq!(cursor.advance(&diff, 0), Ok((0, Some(ordinal))));
            assert!(cursor.advance(&XlsxDiff { opc: None, xml_parts: None }, grant).is_err());
        }
    }
}

''' + zip_impl + xlsx_impl + "fn main() {\n" + checks + "\n}\n")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual package and worksheet shape projections passed {len(fixtures)} cases seeded by an openpyxl XLSX")

print(f"Actual link checks matched {len(link_tests) * 4} independent path/grant cases")

print(f"Actual original package inventory checks passed {len(inventory_fixtures) * 4} openpyxl and SQLite cases")

print(f"Actual workbook append-location checks passed {len(location_fixtures) * 4} lxml/openpyxl cases")

print(f"Actual authored worksheet entry checks passed {len(entry_fixtures) * 4} XML and UTF-16 cases")

print(f"Actual worksheet roster checks passed {len(roster_fixtures) * 4} XML and lowercase cases")

print(f"Actual workbook metadata matcher passed {len(metadata_fixtures) * 4} lxml sparse-edit cases")

print(f"Composed worksheet structural proof passed {len(proof_fixtures) * 4} independent cases")

print(f"Original-source worksheet append proof and workbook locator passed {len(retained_cases)} retained cases on an openpyxl workbook")

print(f"Actual OPC staging and reversible swap passed {len(stage_fixtures)} openpyxl package cases")

print(f"Actual cold transaction passed {len(xml_placements)} forward and inverse placement cases, including rollback, against openpyxl lineage")

print(f"Actual private Post layout gate matched {len(layout_fixtures)} openpyxl table cases")
