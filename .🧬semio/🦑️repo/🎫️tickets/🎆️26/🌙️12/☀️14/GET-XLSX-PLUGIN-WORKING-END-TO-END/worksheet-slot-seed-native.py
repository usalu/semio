"""🍃 Run the production worksheet slot owner with lxml/openpyxl input and a modeled Store turn."""

import io
import json
import pathlib
import posixpath
import sqlite3
import subprocess
import sys
import tempfile
import zipfile

from lxml import etree
import openpyxl

ticket = pathlib.Path(__file__).parent
base = pathlib.Path(sys.argv[1]).resolve()
address = base / "🧬️schema/💡️inferences/🧭️cell-address"
vocab = base / "🧬️schema/🗣️vocabulary"
editor = base / "✏️editor/📚️worksheet-name"
encode = lambda value: json.dumps(value, ensure_ascii=False)
cases = json.loads((editor / "slot-seed.json").read_text())
main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"

def model(node, inherited):
    if not isinstance(node.tag, str):
        return "XmlNode::Other"
    local = etree.QName(node).localname
    qualified = f"{node.prefix}:{local}" if node.prefix else local
    attrs = [(f"xmlns:{prefix}" if prefix else "xmlns", uri) for prefix, uri in node.nsmap.items() if inherited.get(prefix) != uri]
    for key, value in node.attrib.items():
        attr = etree.QName(key)
        prefix = next((name for name, uri in node.nsmap.items() if name and uri == attr.namespace), None)
        attrs.append((f"{prefix}:{attr.localname}" if prefix else attr.localname, value))
    attrs = ", ".join(f"Attribute {{ name: {encode(key)}.into(), value: {encode(value)}.into() }}" for key, value in attrs)
    body = ", ".join(model(child, node.nsmap) for child in node)
    return f"XmlNode::Element {{ name: {encode(qualified)}.into(), attrs: vec![{attrs}], children: vec![{body}] }}"

checks = []
for case in cases:
    book = openpyxl.Workbook()
    book.active.title = case["names"][0]
    for name in case["names"][1:]:
        book.create_sheet(name)
    memory = io.BytesIO()
    book.save(memory)
    with zipfile.ZipFile(io.BytesIO(memory.getvalue())) as archive:
        root = etree.fromstring(archive.read("xl/workbook.xml"))
        xml = [name for name in archive.namelist() if name.endswith(".xml") and name != "[Content_Types].xml"]
        types = etree.fromstring(archive.read("[Content_Types].xml"))
        overrides = [entry.get("PartName") for entry in types if entry.get("PartName")]
        owners = sorted("" if name == "_rels/.rels" else name.removesuffix(".rels").replace("/_rels/", "/") for name in archive.namelist() if name.endswith(".rels"))
        owner_index = owners.index("xl/workbook.xml")
        rows = etree.fromstring(archive.read("xl/_rels/workbook.xml.rels"))
        workbook_edges = [(entry.get("Id"), entry.get("Type"), entry.get("Target")) for entry in rows]
    opaque = case.get("extraOpaque", [])
    with sqlite3.connect(":memory:") as sql:
        sql.execute("create table parts (name text collate nocase primary key)")
        sql.executemany("insert or ignore into parts values (?)", [(name.lstrip("/"),) for name in xml + opaque + overrides])
        part_ordinal = next(ordinal for ordinal in range(1, len(xml) + len(opaque) + len(overrides) + 2) if sql.execute("select 1 from parts where name=?", (f"xl/worksheets/sheet{ordinal}.xml",)).fetchone() is None)
    list_ = root.find(f"{{{main}}}sheets")
    assert [entry.get("name") for entry in list_] == case["names"]
    for entry, id_ in zip(list_, case["ids"], strict=True):
        entry.set("sheetId", str(id_))
    stem = "Sheet" if case["locale"] == "en" else "Tabelle"
    occupied_names = {entry.get("name").casefold() for entry in list_}
    first_free = lambda values: next(candidate for candidate in range(1, len(values) + 2) if candidate not in values)
    expected = {"stem": stem, "suffix": next(candidate for candidate in range(len(list_) + 1, 2 * len(list_) + 2) if f"{stem}{candidate}".casefold() not in occupied_names), "id": first_free([int(entry.get("sheetId")) for entry in list_]), "partOrdinal": part_ordinal, "relationshipOwner": owner_index}
    relationship_ordinal = next(i for i in range(1, len(workbook_edges) + 2) if f"rId{i}" not in {edge[0] for edge in workbook_edges})
    expected["openpyxlRelationshipOrdinal"] = relationship_ordinal
    assert expected == {key: value for key, value in case["expected"].items() if key != "mountedRelationshipOrdinal"}
    prefix = case.get("sheetsPrefix", "")
    if prefix:
        encoded = etree.tostring(root).replace(b"<sheets>", f'<{prefix}:sheets xmlns:{prefix}="{main}">'.encode(), 1)
        encoded = encoded.replace(b"</sheets>", f"</{prefix}:sheets>".encode(), 1)
        root = etree.fromstring(encoded)
        list_ = root.find(f"{{{main}}}sheets")
        assert list_.prefix == prefix
    if active_tab := case.get("activeTab"):
        root.find(f"{{{main}}}bookViews/{{{main}}}workbookView").set("activeTab", active_tab)
    view_edits = sum(int(view.get(key, 0)) >= len(case["names"]) for view in root.findall(f"{{{main}}}bookViews/{{{main}}}workbookView") for key in ("activeTab", "firstSheet"))
    last_sheet = list_.findall(f"{{{main}}}sheet")[-1]
    last_sheet_child = list_.index(last_sheet)
    relationship_key = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
    relationship_index = next(i + 1 for i, edge in enumerate(workbook_edges) if edge[0] == last_sheet.get(relationship_key))
    neighbor_target = workbook_edges[relationship_index - 1][2]
    part = neighbor_target[1:] if neighbor_target.startswith("/") else posixpath.normpath(posixpath.join("xl", neighbor_target))
    part_index = xml.index(part) + 1
    override_index = overrides.index("/" + part) + 1
    if comment := case.get("sheetsTrailingComment"):
        list_.append(etree.Comment(comment))
    append = (xml.index("xl/workbook.xml"), root.index(list_), len(list_), last_sheet_child, relationship_index, part_index, override_index)
    locale = case["locale"].title()
    bytes_ = lambda values: ", ".join(encode(value) for value in values)
    edges = ", ".join("(" + ", ".join(encode(field) for field in row) + ")" for row in workbook_edges)
    checks.append(f"check({model(root, {})}, &[{bytes_(xml)}], &[{bytes_(opaque)}], &[{bytes_(overrides)}], &[{bytes_(owners)}], &[{edges}], Locale::{locale}, WorksheetSlotSeed {{ stem: {encode(stem)}, suffix: {expected['suffix']}, sheet_id: {expected['id']}, part_ordinal: {part_ordinal}, relationship_owner: {owner_index}, relationship: WorksheetRelationshipChoice {{ ordinal: {relationship_ordinal}, dialect: WorksheetRelationshipDialect::Transitional }} }}, {append}, {encode(prefix)}, {view_edits});")

collision_fixtures = json.loads((vocab / "worksheet-part-collision.json").read_text())
with sqlite3.connect(":memory:") as sql:
    sql.execute("create table occupied(path text collate nocase)")
    for case in collision_fixtures:
        sql.execute("delete from occupied")
        sql.executemany("insert into occupied values (?)", [(p.lstrip("/"),) for p in case["names"]])
        occupied = sql.execute("select 1 from occupied where path = ?", (case["part"],)).fetchone() is not None
        assert occupied == case["occupied"], case
        vals = ", ".join(encode(name) for name in case["names"])
        checks.append(f"check_collision({encode(case['part'])}, &[{vals}], {str(occupied).lower()});")

relationship_fixture = json.loads((vocab / "worksheet-relationship-slot.json").read_text())
relationship_constants = "\n".join(line for line in (vocab / "🦀️.rs").read_text().splitlines() if line.startswith(("pub const REL_TYPE_WORKSHEET:", "pub const REL_TYPE_WORKSHEET_STRICT:")))
relationship_ns = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
strict_ns = "http://purl.oclc.org/ooxml/officeDocument/relationships"
authored_names = json.loads((vocab / "worksheet-authored-relationship-names.json").read_text())
for case in authored_names:
    sheet = case["element"]
    declaration, attribute = case["declaration"], case["attribute"]
    sheet_namespace = main if case["workbook"] == "transitional" else "http://purl.oclc.org/ooxml/spreadsheetml/main"
    relationship_namespace = relationship_ns if case["relationships"] == "transitional" else strict_ns
    prefix = sheet.partition(":")[0] if ":" in sheet else ""
    bindings = {"r": "urn:other", "rels": "urn:other"}
    if prefix:
        bindings[prefix] = sheet_namespace
    parent_bindings = " ".join(f'xmlns:{key}="{value}"' for key, value in bindings.items())
    xml = f'<sheets xmlns="{sheet_namespace}" {parent_bindings}><{sheet} {declaration}="{relationship_namespace}" {attribute}="rId3"/></sheets>'
    parent = etree.fromstring(xml.encode())
    element = parent[0]
    assert element.tag == f"{{{sheet_namespace}}}sheet"
    assert element.get(f"{{{relationship_namespace}}}id") == "rId3"
    assert all(parent.nsmap[key] == value for key, value in bindings.items())
    names = ", ".join(encode(value) for value in (declaration, attribute))
    checks.append(f"assert_eq!(standards::v_ecma_376::subsets::base::schema::vocabulary::authored_worksheet_relationship_attributes({encode(sheet)}), ({names}));")

def relationship_type(name):
    if name == "transitionalWorksheet":
        return f"{relationship_ns}/worksheet"
    if name == "strictWorksheet":
        return f"{strict_ns}/worksheet"
    if name == "customWorksheet":
        return "urn:custom/worksheet"
    if name == "strictLikeWorksheet":
        return f"{strict_ns}-alternate/worksheet"
    return f"urn:other/{name}"

with sqlite3.connect(":memory:") as sql:
    sql.execute("create table ids (name text collate binary primary key)")
    for case in relationship_fixture:
        edges = [(f"rId{ordinal + 1}", "transitionalWorksheet") for ordinal in range(case["dense"])] if "dense" in case else case["edges"]
        sql.execute("delete from ids")
        sql.executemany("insert into ids values (?)", [(key,) for key, _ in edges])
        ordinal = next(candidate for candidate in range(1, len(edges) + 2) if sql.execute("select 1 from ids where name=?", (f"rId{candidate}",)).fetchone() is None)
        dialect = next(("strict" if kind == "strictWorksheet" else "transitional" for _, kind in edges if kind in ["strictWorksheet", "transitionalWorksheet"]), case["fallback"])
        assert (ordinal, dialect) == (case["ordinal"], case["dialect"]), case
        vals = ", ".join(f"({encode(key)}, {encode(relationship_type(kind))})" for key, kind in edges)
        checks.append(f"check_relationship_slot(&[{vals}], WorksheetRelationshipDialect::{case['fallback'].title()}, {ordinal}, WorksheetRelationshipDialect::{dialect.title()});")

owner_fixture = json.loads((address / "relationship-owner-selection.json").read_text())
with sqlite3.connect(":memory:") as sql:
    sql.execute("create table owners (name text collate binary primary key)")
    for case in owner_fixture:
        sql.execute("delete from owners")
        sql.executemany("insert into owners values (?)", [(key,) for key in case["owners"]])
        ordered = [key for key, in sql.execute("select name from owners order by name collate binary")]
        index = ordered.index(case["owner"]) if case["owner"] in ordered else None
        assert index == case["index"]
        keys = ", ".join(encode(key) for key in ordered)
        expected = f"Some({index})" if index is not None else "None"
        checks.append(f"check_relationship_owner(&[{keys}], {encode(case['owner'])}, {expected});")

source = (address / "🦀️.rs").read_text()
workbook_selection = (base / "🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs").read_text()
sheets_cursor = workbook_selection[workbook_selection.index("/// 📚️ Resumable selection of the first SpreadsheetML"):workbook_selection.index("/// 📦️ Incremental first-match XML part lookup")]
cursors = sheets_cursor + source[source.index("/// 📄️ Resumable selection of the sheetData child"):source.index("fn worksheet_root_matches")]
relationships = (base / "🧬️schema/📘️workbook-selection/relationship-owner.rs").read_text().split("use semio_s_artifact_stdio_zip_opc::opc::OpcPackage;", 1)[1]
qnames = (vocab / "🏷️qualified-names/🦀️.rs").read_text().split("use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;", 1)[1]
names = (editor / "🦀️.rs").read_text()
name_stream = names[names.index("/// 📒️ Holds a resumable workbook name cursor"):names.index("/// 🧮️ One cancellable collector")]
language = names[names.index("fn name_language("):]
module_table = f"""
extern crate self as semio_framework_value;
extern crate self as semio_plugin;
extern crate self as semio_ui_locale;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_vocabulary;
extern crate self as semio_s_artifact_stdio_xlsx_base_inferences;
extern crate self as semio_s_artifact_stdio_xlsx_base_commands;
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_zip;
pub mod opc {{ pub use crate::RelationshipTargetCursor; }}
pub mod schema {{ pub mod snapshot {{ pub use crate::XmlNode; }} }}
pub mod standards {{ pub mod v_ecma_376 {{ pub mod subsets {{ pub mod base {{ pub mod schema {{
    pub mod vocabulary {{
        #[path = {encode(str(vocab / "sheet-id.rs"))}] pub mod sheet_id;
        #[path = {encode(str(vocab / "worksheet-part-ordinal.rs"))}] mod worksheet_part_ordinal;
        pub use worksheet_part_ordinal::{{WorksheetPartOrdinalCursor, WorksheetPartOrdinalStatus}};
        #[path = {encode(str(vocab / "worksheet-part-selection.rs"))}] mod worksheet_part_selection;
        pub use worksheet_part_selection::{{WorksheetPartCollisionCursor, WorksheetPartNameAllocator, WorksheetRelationshipTarget}};
        use crate::{{REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, R_NS, R_NS_STRICT, SML_NS_STRICT}};
        #[path = {encode(str(vocab / "worksheet-relationship-slot.rs"))}] mod worksheet_relationship_slot;
        pub use worksheet_relationship_slot::{{authored_worksheet_relationship_attributes, WorksheetRelationshipAllocator, WorksheetRelationshipChoice, WorksheetRelationshipDialect}};
    }}
    pub mod snapshot {{ pub use crate::{{ContentTypeOverrideCursor, XlsxSnapshot}}; pub use crate::append_metadata::{{AppendMetadataCursor, AppendMetadataKind, AppendMetadataStep}}; }}
    pub mod inferences {{ pub mod cell_address {{
        pub use crate::workbook_ids::WorkbookSheetIdAllocator;
        pub use crate::{{WorkbookRelationshipOwnerCursor, WorksheetAttributeCursor, WorksheetPartCursor, WorksheetRelationshipCursor}};
        pub mod worksheet_identity {{ pub use crate::{{WorksheetIdentityCursor, WorksheetIdentityStatus}}; }}
    }} pub mod inventory {{ pub use crate::PackagePartNames; }} }}
}} }} }} }} }}
#[path = {encode(str(address / "worksheet-sheet-id.rs"))}]
mod workbook_ids;
mod worksheet_name {{
    use super::*;
    use collector::{{NameLanguage, NameRead, NameReader, NameSourceBinding}};
    #[path = {encode(str(editor / "collector.rs"))}]
    pub mod collector;
    {name_stream}
    {language}
    #[path = {encode(str(editor / "slot.rs"))}]
    pub mod slot;
}}
use worksheet_name::slot::{{RetainedWorksheetSlot, WorksheetSlotSeed}};
use standards::v_ecma_376::subsets::base::schema::vocabulary::{{WorksheetRelationshipAllocator, WorksheetRelationshipChoice, WorksheetRelationshipDialect}};
pub mod retained_source {{
    use super::*;
    #[path = {encode(str(base / "✏️editor/📖️worksheet-read/effect.rs"))}]
    pub mod effect;
    pub struct OriginalWorksheetRead {{ pub owner: Arc<XlsxSnapshot>, pub source: usize }}
    impl OriginalWorksheetRead {{
        pub fn scratch_issuer(&self, cx: &StepContext<'_>) -> Result<(&XlsxSnapshot, u64, [u8;32]), ValueError> {{
            if cx.source != self.source {{ return Err(ValueError::invariant("wrong source")); }}
            Ok((&self.owner, 1, [1;32]))
        }}
        pub fn snapshot(&self) -> &XlsxSnapshot {{ &self.owner }}
        pub fn lease(&self) -> Option<(usize, u16, u64)> {{ Some((self.source, 1, 1)) }}
        pub fn current(&self) -> bool {{ true }}
        pub fn matches(&self, generation: u64, revision: [u8;32], owner: &Arc<XlsxSnapshot>) -> bool {{
            generation == 1 && revision == [1;32] && Arc::ptr_eq(&self.owner, owner)
        }}
    }}
}}
use retained_source::OriginalWorksheetRead;
"""

support = r"""
use std::{sync::Arc, marker::PhantomData};
const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships"];
const R_NS: &str = OFFICE_RELATIONSHIP_NAMESPACES[0];
const R_NS_STRICT: &str = OFFICE_RELATIONSHIP_NAMESPACES[1];
const SML_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
pub struct Attribute { name: String, value: String }
pub enum XmlNode { Element { name: String, attrs: Vec<Attribute>, children: Vec<XmlNode> }, Other }
struct Part { path: String }
struct OpcPackage { parts: Vec<Part>, content_types: Types, relationships: RelationshipRows }
struct Relation { id: String, rel_type: String, target: String }
struct RelationshipRows(Vec<(String, Vec<Relation>)>);
impl RelationshipRows { fn as_rows(&self) -> &[(String, Vec<Relation>)] { &self.0 } }
struct Types { overrides: Vec<(String, String)> }
pub struct XlsxSnapshot { root: XmlNode, xml_parts: Vec<Part>, opc: OpcPackage }
#[derive(Clone, Copy)]
pub enum Locale { En, De }
pub enum WorksheetIdentityStatus { Progress, NeedBudget(usize), NeedWorkbookBytes(usize), Complete, Unsupported }
#[derive(Default)]
pub struct WorksheetIdentityCursor { path: usize, list: WorkbookSheetsCursor, part: Option<usize> }
impl WorksheetIdentityCursor {
    pub fn advance_workbook_sheets(&mut self, snapshot: &XlsxSnapshot, bytes: &mut [u8], maximum: usize) -> Result<(usize, WorksheetIdentityStatus), &'static str> {
        let path = b"xl/workbook.xml";
        if bytes.len() < path.len() { return Ok((0, WorksheetIdentityStatus::NeedWorkbookBytes(path.len()))); }
        if self.path < path.len() {
            let count = maximum.min(path.len() - self.path);
            let end = self.path + count;
            bytes[self.path..end].copy_from_slice(&path[self.path..end]);
            self.path = end;
            return Ok((count, WorksheetIdentityStatus::Progress));
        }
        self.part = snapshot.xml_parts.iter().position(|part| part.path == "xl/workbook.xml");
        let (used, done) = self.list.advance(&snapshot.root, maximum)?;
        Ok((used, if done { WorksheetIdentityStatus::Complete } else { WorksheetIdentityStatus::Progress }))
    }
    pub fn workbook_sheets_source<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<(&'a XmlNode, &'a XmlNode, &'a str), &'static str> {
        let XmlNode::Element { children, .. } = &snapshot.root else { return Err("root"); };
        Ok((&snapshot.root, &children[self.list.child_index().ok_or("list")?], SML_NS))
    }
    pub fn workbook_sheets_indices(&self) -> Option<(usize, usize)> { Some((self.part?, self.list.child_index()?)) }
    pub fn workbook_sheets_prefix<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a str, &'static str> {
        let (_, sheets, _) = self.workbook_sheets_source(snapshot)?;
        self.list.selected_prefix(sheets).ok_or("missing selected sheets prefix")
    }
    pub fn workbook_path<'a>(&self, path: &'a [u8]) -> Option<&'a [u8]> { path.get(..self.path) }
}

#[derive(Clone, Copy, Debug)]
pub struct ValueError(&'static str);
impl ValueError {
    pub fn invariant(error: &'static str) -> Self { Self(error) }
    pub fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
}
#[derive(Clone, Copy, Default)]
pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
#[derive(Clone, Copy, Default)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize, pub released_bytes: usize }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
pub struct RetainedWorkOutcome<T, E> { pub result: Result<T, E>, pub work: u64 }
pub enum RetainedWorkPoll<T, E> { Complete(RetainedWorkOutcome<T, E>) }
pub struct RetainedAllocationEffect<'a> { work: u64, fuel: u64, actual: Option<usize>, lifetime: PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
    pub fn performed(&mut self, units: u64) -> Result<bool, ValueError> {
        if self.work + units > self.fuel { return Ok(false); }
        self.work += units;
        Ok(true)
    }
    pub fn performed_work(&self) -> u64 { self.work }
    pub fn actual(&mut self) -> &mut Option<usize> { &mut self.actual }
}
pub mod native_decoding {
    use super::*;
    pub fn allocate_empty_vec<T>(count: usize, actual: &mut Option<usize>) -> Result<Vec<T>, ValueError> {
        assert!(actual.is_none());
        let next = Vec::with_capacity(count);
        *actual = Some(next.capacity() * std::mem::size_of::<T>());
        Ok(next)
    }
}
pub mod retained_command {
    pub mod __job {
        pub use crate::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_source_effect_step, receive_original_retained_work};
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct OriginalSourceBinding(usize);
impl OriginalSourceBinding {
    pub fn borrow(cx: &StepContext<'_>) -> Self { Self(cx.source) }
}
pub type OriginalTurnFailure = ValueError;
pub enum InteractiveJobCloseStep { Complete { progress: RetainedCloneProgress }, Pending { progress: RetainedCloneProgress } }
#[derive(Clone, Copy)]
pub struct Grant { pub maximum_items: usize }
pub struct StepContext<'a> {
    source: usize, fuel: u64, max: usize, retired: bool, cancelled: bool, bytes: usize,
    progress: RetainedCloneProgress, life: PhantomData<&'a ()>,
}
impl StepContext<'_> {
    pub fn original_source_parent(&self) -> Result<&Self, OriginalTurnFailure> { Ok(self) }
    pub fn validate_borrowed_context(&self, _: &Self) -> Result<(), OriginalTurnFailure> { Ok(()) }
    pub fn original_retirement_active(&self) -> bool { self.retired }
    pub fn is_cancelled(&self) -> bool { self.cancelled }
    pub fn should_yield(&self) -> bool { false }
    pub fn fuel_remaining(&self) -> u64 { self.fuel }
    pub fn retained_work_can_enter(&self, demand: RetirementDemand) -> bool { demand.copy_bytes <= self.bytes }
    pub fn retained_grant(&self) -> Grant { Grant { maximum_items: self.max } }
    pub fn with_original_source_effect<T>(&mut self, _: Grant, run: impl FnOnce(&mut StepContext<'_>, &mut RetainedAllocationEffect<'_>) -> T) -> Result<Option<(T,u64)>, OriginalTurnFailure> {
        let mut effect = RetainedAllocationEffect { work: 0, fuel: self.fuel, actual: None, lifetime: PhantomData };
        let outcome = run(self, &mut effect);
        Ok(Some((outcome, effect.work)))
    }
}
pub fn receive_original_retained_work(cx: &mut StepContext<'_>, turn: RetainedWorkOutcome<RetainedCloneStep, ValueError>) -> Result<RetainedCloneStep, OriginalTurnFailure> {
    assert!(turn.work <= cx.fuel);
    if let Ok(RetainedCloneStep::Complete(progress)) = &turn.result {
        assert!(progress.copied_items <= cx.max && progress.copied_bytes <= cx.bytes);
        cx.progress.copied_items += progress.copied_items;
        cx.progress.retained_capacity_bytes += progress.retained_capacity_bytes;
        cx.progress.released_bytes += progress.released_bytes;
    }
    turn.result
}
pub fn close_original_source_effect_step(cx: &mut StepContext<'_>, _: RetirementDemand, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneStep, ValueError>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    let (RetainedWorkPoll::Complete(turn), _) = cx.with_original_source_effect(grant, |_, effect| run(effect))?.unwrap();
    let settled = receive_original_retained_work(cx, turn)?;
    let progress = match settled { RetainedCloneStep::Complete(v) | RetainedCloneStep::Progress(v) => v };
    Ok(InteractiveJobCloseStep::Pending { progress })
}
"""

verify = r"""
fn check_relationship_slot(edges: &[(&str, &str)], fallback: WorksheetRelationshipDialect, ordinal: usize, dialect: WorksheetRelationshipDialect) {
    for grant in [1, 2, 7, 64, usize::MAX] {
        let mut cursor = WorksheetRelationshipAllocator::default();
        let mut words = vec![u64::MAX; WorksheetRelationshipAllocator::required_words(edges.len()).unwrap()];
        let edge = |index: usize| edges.get(index).copied();
        assert!(cursor.advance(edges.len(), edge, fallback, &mut [], 1).is_err());
        assert_eq!(cursor.advance(edges.len(), edge, fallback, &mut words, 0), Ok((0, None)));
        let chosen = (0..4096).find_map(|_| {
            let (work, choice) = cursor.advance(edges.len(), edge, fallback, &mut words, grant).unwrap();
            assert!(work <= grant);
            choice
        }).unwrap();
        assert_eq!(chosen, WorksheetRelationshipChoice { ordinal, dialect });
        assert_eq!(cursor.advance(edges.len(), edge, fallback, &mut words, 0), Ok((0, Some(chosen))));
    }
}

fn relation_rows(owners: &[&str]) -> RelationshipRows {
    RelationshipRows(owners.iter().map(|name| (String::from(*name), vec![
        Relation { id: "Id".into(), rel_type: "urn:control/other".into(), target: "wrong.xml".into() },
        Relation { id: "rId3".into(), rel_type: "urn:control/worksheet".into(), target: "expected.xml".into() },
    ])).collect())
}

fn check_relationship_owner(owners: &[&str], path: &str, expected: Option<usize>) {
    let package = OpcPackage { parts: Vec::new(), content_types: Types { overrides: Vec::new() }, relationships: relation_rows(owners) };
    for maximum in [1, 2, 7, 64, usize::MAX] {
        let mut selected = WorkbookRelationshipOwnerCursor::default();
        for _ in 0..256 {
            let (work, done) = selected.advance(&package, path.as_bytes(), maximum);
            assert!(work <= maximum);
            if done { break; }
        }
        assert_eq!(selected.index(), expected);
        for (search, suffix, matched) in [("rId3", false, expected.is_some()), ("Rid3", false, false), ("/worksheet", true, expected.is_some())] {
            let mut cursor = WorksheetRelationshipCursor::default();
            let complete = (0..256).any(|_| {
                let (work, done) = if suffix { cursor.advance_type_suffix(&package, path.as_bytes(), search, maximum) }
                    else { cursor.advance(&package, path.as_bytes(), search, maximum) };
                assert!(work <= maximum);
                done
            });
            assert!(complete);
            assert_eq!(cursor.target(&package), matched.then_some("expected.xml"));
        }
    }
}

fn check_collision(path: &str, names: &[&str], expected: bool) {
    use standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetPartCollisionCursor;
    for grant in [1, 2, 7, 64] {
        let mut cursor = WorksheetPartCollisionCursor::default();
        let name = |index: usize| names.get(index).copied();
        assert_eq!(cursor.advance(path, names.len(), name, 0), Ok((0, None)));
        let actual = (0..4096).find_map(|_| {
            let (work, collision) = cursor.advance(path, names.len(), name, grant).unwrap();
            assert!(work <= grant);
            collision
        }).expect("collision search did not settle");
        assert_eq!(actual, expected);
    }
}

fn check(root: XmlNode, xml: &[&str], opaque: &[&str], overrides: &[&str], owners: &[&str], edges: &[(&str, &str, &str)], locale: Locale, expected: WorksheetSlotSeed, append: (usize, usize, usize, usize, usize, usize, usize), prefix: &str, view_edits: usize) {
    let parts = |paths: &[&str]| paths.iter().map(|name| Part { path: (*name).into() }).collect();
    let content_types = Types { overrides: overrides.iter().map(|name| (String::from(*name), String::new())).collect() };
    let mut relationships = relation_rows(owners);
    relationships.0.iter_mut().find(|row| row.0 == "xl/workbook.xml").unwrap().1 = edges.iter().map(|(id, kind, target)| Relation { id: (*id).into(), rel_type: (*kind).into(), target: (*target).into() }).collect();
    let owner = Arc::new(XlsxSnapshot { root, xml_parts: parts(xml), opc: OpcPackage { parts: parts(opaque), content_types, relationships } });
    for grant in [1, 2, 7, 64] {
        let read = OriginalWorksheetRead { owner: owner.clone(), source: 11 };
        let mut cx = StepContext { source: 11, fuel: grant, max: grant as usize, retired: false, cancelled: false, bytes: usize::MAX, progress: Default::default(), life: PhantomData };
        let mut slot = RetainedWorksheetSlot::new(Some(locale)).unwrap();
        assert!(slot.append_target(&read, &cx).is_err());
        cx.cancelled = true;
        assert!(slot.advance(&read, &owner, 1, [1;32], &mut cx).unwrap().is_none());
        assert_eq!(cx.progress.copied_items, 0);
        cx.cancelled = false;
        cx.bytes = 0;
        assert!(slot.advance(&read, &owner, 1, [1;32], &mut cx).unwrap().is_none());
        assert_eq!(cx.progress.copied_items, 0);
        cx.bytes = usize::MAX;
        assert!(slot.advance(&read, &owner, 2, [1;32], &mut cx).is_err());
        let result = (0..4096).find_map(|_| slot.advance(&read, &owner, 1, [1;32], &mut cx).unwrap()).unwrap();
        assert_eq!(result, expected);
        assert!(cx.progress.retained_capacity_bytes > 8);
        let target = slot.append_target(&read, &cx).unwrap();
        assert_eq!(target.workbook_path, b"xl/workbook.xml");
        assert_eq!(target.workbook_parent, b"xl/");
        assert_eq!(target.relationship_target.to_string(), format!("worksheets/sheet{}.xml", expected.part_ordinal));
        assert_eq!((target.workbook_part, target.sheets_child, target.physical_index, target.last_sheet_child.unwrap(), target.relationship_index, target.part_index, target.override_index), append);
        assert_eq!((target.sheets_prefix, target.namespace), (prefix, SML_NS));
        assert_eq!(target.view_metadata_edits, view_edits);
        assert_eq!(target.relationship_attributes, ("xmlns:r", "r:id"));
        assert_eq!(slot.advance(&read, &owner, 1, [1;32], &mut cx).unwrap(), Some(expected));
        let other = OriginalWorksheetRead { owner: owner.clone(), source: 12 };
        cx.source = 12;
        assert!(slot.advance(&other, &owner, 1, [1;32], &mut cx).is_err());
        assert!(slot.append_target(&other, &cx).is_err());
        cx.retired = true;
        assert!(slot.close_step(&other, &mut cx).is_err());
        cx.source = 11;
        for _ in 0..3 {
            slot.close_step(&read, &mut cx).unwrap();
        }
        assert_eq!(cx.progress.released_bytes, cx.progress.retained_capacity_bytes);
        assert!(slot.append_target(&read, &cx).is_err());
    }
}
"""

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
inventory = (base / "🧬️schema/📸️snapshot/package-part-names.rs").read_text()
package_names = inventory[inventory.index("/// 📦 Borrows the package names"):]
append_metadata = (base / "🧬️schema/📘️workbook-selection/append-metadata.rs").read_text().split("#[cfg(test)]", 1)[0].split("\n", 1)[1]
append_metadata = "pub use standards::v_ecma_376::subsets::base::schema::vocabulary::sheet_id;\nmod append_metadata {\n" + append_metadata + "\n}\n"
package_cursor = (base / "🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs").read_text()
package_cursor = package_cursor[package_cursor.index("/// 📦️ Incremental first-match XML part lookup"):]
override_cursor = (base / "🧬️schema/📘️workbook-selection/override-path.rs").read_text().split("#[cfg(test)]", 1)[0].split("use semio_s_artifact_stdio_zip_opc::opc::OpcPackage;", 1)[1]
relationship_target = (base.parents[4] / "🎒️zip/📦️opc/🔗️relationships/🧭️target/🦀️.rs").read_text().split("#[cfg(test)]", 1)[0].split("\n", 1)[1]
package_cursor += """
pub trait XmlPartPaths { fn part_path_at(&self, index: usize) -> Option<&str>; }
impl XmlPartPaths for XlsxSnapshot { fn part_path_at(&self, index: usize) -> Option<&str> { self.xml_parts.get(index).map(|part| part.path.as_str()) } }
"""
rustc = subprocess.check_output(["rustup", "which", "rustc"], text=True).strip()
with tempfile.TemporaryDirectory(dir=generated) as scratch:
    path = pathlib.Path(scratch) / "worksheet_slot_seed.rs"
    path.write_text(module_table + support + relationship_constants + "\n" + package_names + package_cursor + relationship_target + override_cursor + append_metadata + qnames + relationships + cursors + verify + "fn main() {" + "\n".join(checks) + "}")
    binary = path.parent / "probe"
    subprocess.run([rustc, "--edition=2021", "-A", "private_interfaces", "-A", "dead_code", str(path), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print(f"Actual slot owner, physical append, localized collector and numeric allocator matched {len(cases) * 4} oracle and modeled turn cases")
print(f"Actual relationship owner and edge readers matched SQLite in {len(owner_fixture) * 5} grant cases")
print(f"Actual relationship ID and dialect allocation matched SQLite in {len(relationship_fixture) * 5} grant cases")

print(f"Local worksheet relationship declarations matched lxml in {len(authored_names)} strict and transitional cases")

print(f"Actual XML/opaque/override collision rule matched SQLite in {len(collision_fixtures) * 4} grant cases")
