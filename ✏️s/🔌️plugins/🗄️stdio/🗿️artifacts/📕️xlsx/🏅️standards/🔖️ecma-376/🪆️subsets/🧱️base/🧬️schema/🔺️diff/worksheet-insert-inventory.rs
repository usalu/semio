//! 🗂️ Bounded original-package checks for an authored worksheet insertion.

use super::{worksheet_insert_link::match_bytes, WorksheetInsertLinkCursor, XlsxDiff};
use crate::standards::v_ecma_376::subsets::base::schema::{
    snapshot::{PackagePartNames, WorkbookSheetNameCursor, WorkbookSheetNameStep, WorkbookSheetsCursor, WorksheetAttributeCursor, WorksheetRelationshipCursor, XlsxSnapshot},
    vocabulary::{
        authored_worksheet_relationship_attributes, sheet_id::{SheetIdCursor, SheetIdStatus}, REL_TYPE_WORKSHEET_STRICT,
        R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, WorksheetNamespaceCursor, WorksheetPartCollisionCursor,
        WorksheetQualifiedNameCursor, WorksheetTitleCursor, WorksheetTitleStep,
    },
};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};

#[derive(Clone, Copy, Debug, Default)]
enum Stage {
    #[default]
    Links,
    Workbook,
    Relationship,
    Part,
    Complete,
}

/// 📍 Original package positions proved to be available for the candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetInsertInventory {
    pub workbook_part: usize,
    pub relationship_owner: usize,
    pub part_ordinal: usize,
    pub part_insert_index: usize,
}

/// 🛡️ Checks original workbook and package references before reserving candidate storage.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetInsertInventoryCursor {
    stage: Stage,
    source: Option<(usize, usize, usize)>,
    links: WorksheetInsertLinkCursor,
    offset: usize,
    part_ordinal: usize,
    relationship: WorksheetRelationshipCursor,
    collision: WorksheetPartCollisionCursor,
    inventory: Option<WorksheetInsertInventory>,
}

impl WorksheetInsertInventoryCursor {
    /// ⏭ Checks one unchanged snapshot and candidate, using the workbook part resolved by the original-source locator.
    pub fn advance(
        &mut self,
        snapshot: &XlsxSnapshot,
        workbook_part: usize,
        diff: &XlsxDiff,
        maximum_work: usize,
    ) -> Result<(usize, Option<WorksheetInsertInventory>), &'static str> {
        let source = (std::ptr::from_ref(snapshot) as usize, std::ptr::from_ref(diff) as usize, workbook_part);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet insertion original source changed");
        }
        if matches!(self.stage, Stage::Complete) {
            return Ok((0, self.inventory));
        }
        if maximum_work == 0 {
            return Ok((0, None));
        }
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        let original = snapshot.xml_parts.get(workbook_part).ok_or("original workbook part is missing")?;
        self.source = Some(source);
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                Stage::Links => {
                    let (used, ordinal) = self.links.advance(diff, remaining)?;
                    remaining -= used;
                    let Some(ordinal) = ordinal else { break };
                    self.part_ordinal = ordinal;
                    Stage::Workbook
                }
                Stage::Workbook => {
                    if !match_bytes(original.path.as_bytes(), shape.workbook_part.as_bytes(), b"", &mut self.offset, &mut remaining, "worksheet insertion changes a different workbook part")? {
                        break;
                    }
                    if shape.part.index > snapshot.xml_parts.len() || shape.override_entry.index > snapshot.opc.content_types.overrides.len() {
                        return Err("worksheet part or override position is outside the original package");
                    }
                    Stage::Relationship
                }
                Stage::Relationship => {
                    let id = &shape.relationship.row.id;
                    if id.is_empty() {
                        return Err("worksheet relationship identity is missing");
                    }
                    let (used, complete) = self.relationship.advance(&snapshot.opc, shape.relationship_owner.as_bytes(), id, remaining);
                    remaining -= used;
                    if !complete {
                        break;
                    }
                    if self.relationship.relationship_index().is_some() {
                        return Err("worksheet relationship identity is already occupied");
                    }
                    let relationship_owner = self.relationship.owner_index().ok_or("original workbook relationship owner is missing")?;
                    let (_, rows) = snapshot.opc.relationships.as_rows().get(relationship_owner)
                        .ok_or("original workbook relationship owner is missing")?;
                    if shape.relationship.index > rows.len() {
                        return Err("worksheet relationship position is outside the original owner");
                    }
                    self.inventory = Some(WorksheetInsertInventory { workbook_part, relationship_owner, part_ordinal: self.part_ordinal, part_insert_index: shape.part.index });
                    Stage::Part
                }
                Stage::Part => {
                    let names = PackagePartNames::new(snapshot);
                    let (used, occupied) = self.collision.advance(&shape.part.row.path, names.count(), |index| names.get(index), remaining)?;
                    remaining -= used;
                    match occupied {
                        None => break,
                        Some(true) => return Err("worksheet part path is already occupied"),
                        Some(false) => {
                            self.stage = Stage::Complete;
                            return Ok((maximum_work - remaining, self.inventory));
                        }
                    }
                }
                Stage::Complete => return Ok((maximum_work - remaining, self.inventory)),
            };
        }
        Ok((maximum_work - remaining, None))
    }
}

/// 📍 Original sheet-list coordinates for an authored append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetAppendLocation {
    pub sheets_child: usize,
    pub entry_index: usize,
    pub namespace: &'static str,
}

#[derive(Clone, Copy, Debug, Default)]
enum LocationStage {
    #[default]
    Name,
    Namespace,
    Sheets,
}

/// 🧭 Checks the original workbook namespace and physical sheet-list append coordinate.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAppendLocationCursor {
    stage: LocationStage,
    source: Option<(usize, usize)>,
    root_name: WorksheetQualifiedNameCursor,
    root_namespace: WorksheetNamespaceCursor,
    sheets: WorkbookSheetsCursor,
    namespace: Option<&'static str>,
    result: Option<WorksheetAppendLocation>,
}

impl WorksheetAppendLocationCursor {
    /// ⏭ Checks the authored location against the unchanged workbook root and diff.
    pub fn advance(&mut self, root: &XmlNode, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, Option<WorksheetAppendLocation>), &'static str> {
        let source = (std::ptr::from_ref(root) as usize, std::ptr::from_ref(diff) as usize);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet append workbook source changed");
        }
        if maximum_work == 0 || self.result.is_some() {
            return Ok((0, self.result));
        }
        let XmlNode::Element { name, children, .. } = root else { return Err("original workbook root is not an element") };
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        self.source = Some(source);
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                LocationStage::Name => {
                    let (used, ready) = self.root_name.advance(name, remaining);
                    remaining -= used;
                    if !ready { break; }
                    LocationStage::Namespace
                }
                LocationStage::Namespace => {
                    let (prefix, local) = self.root_name.parts(name).ok_or("invalid original workbook name")?;
                    if local != "workbook" { return Err("original part is not a workbook"); }
                    let (used, ready) = self.root_namespace.advance(&[root], prefix, remaining);
                    remaining -= used;
                    if !ready { break; }
                    self.namespace = match self.root_namespace.namespace(&[root]) {
                        Some(SML_NS) => Some(SML_NS),
                        Some(SML_NS_STRICT) => Some(SML_NS_STRICT),
                        _ => return Err("original workbook namespace is invalid"),
                    };
                    LocationStage::Sheets
                }
                LocationStage::Sheets => {
                    let namespace = self.namespace.ok_or("original workbook namespace is missing")?;
                    let (used, ready) = self.sheets.advance_for(root, "sheets", &[namespace], remaining)?;
                    remaining -= used;
                    if !ready { break; }
                    let sheets_child = self.sheets.child_index().ok_or("original workbook has no sheet list")?;
                    if sheets_child != shape.sheets_child {
                        return Err("worksheet append changes a different workbook child");
                    }
                    let Some(XmlNode::Element { children: sheets, .. }) = children.get(sheets_child) else { return Err("original sheet list is not an element") };
                    let entry_index = sheets.len();
                    if shape.entry.index != entry_index {
                        return Err("worksheet append does not follow the original sheet-list children");
                    }
                    self.result = Some(WorksheetAppendLocation { sheets_child, entry_index, namespace });
                    return Ok((maximum_work - remaining, self.result));
                }
            };
        }
        Ok((maximum_work - remaining, None))
    }
}

/// 🪪 Source-checked identities of an authored blank worksheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetAppendEntry {
    pub location: WorksheetAppendLocation,
    pub sheet_id: u32,
    pub relationship_ordinal: usize,
    pub title_is_ascii: bool,
}

#[derive(Clone, Copy, Debug, Default)]
enum EntryStage {
    #[default]
    Location,
    Structure,
    ElementName,
    Title,
    SheetId,
    RelationshipId,
    RelationshipOrdinal,
}

/// 📝 Checks the authored entry and blank document against the original workbook.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAppendEntryCursor {
    stage: EntryStage,
    source: Option<(usize, usize)>,
    location: WorksheetAppendLocationCursor,
    offset: usize,
    title: WorksheetTitleCursor,
    number: SheetIdCursor,
    sheet_id: Option<u32>,
    result: Option<WorksheetAppendEntry>,
}

impl WorksheetAppendEntryCursor {
    /// ⏭ Inspects fixed structure, then validates borrowed name and ID bytes under the work grant.
    pub fn advance(&mut self, root: &XmlNode, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, Option<WorksheetAppendEntry>), &'static str> {
        let source = (std::ptr::from_ref(root) as usize, std::ptr::from_ref(diff) as usize);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet append entry source changed");
        }
        if maximum_work == 0 || self.result.is_some() {
            return Ok((0, self.result));
        }
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        let XmlNode::Element { name, attrs, children } = &shape.entry.item else { return Err("worksheet entry is not an element") };
        let [title, sheet_id, declaration, id] = attrs.as_slice() else { return Err("worksheet entry must have four authored attributes") };
        self.source = Some(source);
        let mut remaining = maximum_work;
        while remaining != 0 {
            self.stage = match self.stage {
                EntryStage::Location => {
                    let (used, ready) = self.location.advance(root, diff, remaining)?;
                    remaining -= used;
                    if ready.is_none() { break; }
                    EntryStage::Structure
                }
                EntryStage::Structure => {
                    remaining -= 1;
                    let location = self.location.result.ok_or("original worksheet append location is missing")?;
                    let (declaration_name, id_name) = authored_worksheet_relationship_attributes(name);
                    let relationship_namespace = if shape.relationship.row.rel_type == REL_TYPE_WORKSHEET_STRICT { R_NS_STRICT } else { R_NS };
                    if !children.is_empty()
                        || title.name != "name" || sheet_id.name != "sheetId"
                        || declaration.name != declaration_name || declaration.value != relationship_namespace
                        || id.name != id_name
                    {
                        return Err("worksheet entry attributes do not match its relationship namespace");
                    }
                    if !blank_document(&shape.part.row.document, location.namespace) {
                        return Err("authored worksheet part is not blank or has a different namespace");
                    }
                    EntryStage::ElementName
                }
                EntryStage::ElementName => {
                    let location = self.location.result.ok_or("original worksheet append location is missing")?;
                    let XmlNode::Element { children, .. } = root else { return Err("original workbook root is missing") };
                    let sheets = children.get(location.sheets_child).ok_or("original sheet list is missing")?;
                    let prefix = self.location.sheets.selected_prefix(sheets).ok_or("original sheet list prefix is missing")?;
                    let suffix = if prefix.is_empty() { b"sheet".as_slice() } else { b":sheet".as_slice() };
                    if !match_bytes(name.as_bytes(), prefix.as_bytes(), suffix, &mut self.offset, &mut remaining, "worksheet entry changed the original sheet namespace prefix")? {
                        break;
                    }
                    self.offset = 0;
                    EntryStage::Title
                }
                EntryStage::Title => {
                    let (used, status) = self.title.advance(&title.value, remaining);
                    remaining -= used;
                    match status {
                        WorksheetTitleStep::Pending => break,
                        WorksheetTitleStep::Invalid => return Err("worksheet name is invalid"),
                        WorksheetTitleStep::Valid => EntryStage::SheetId,
                    }
                }
                EntryStage::SheetId => {
                    let (used, status) = positive_decimal(&mut self.number, &sheet_id.value, remaining)?;
                    remaining -= used;
                    match status {
                        SheetIdStatus::Pending => break,
                        SheetIdStatus::Invalid => return Err("worksheet sheetId is invalid"),
                        SheetIdStatus::Value(value) => {
                            self.sheet_id = Some(u32::try_from(value).map_err(|_| "worksheet sheetId is outside its range")?);
                            self.number = SheetIdCursor::default();
                            EntryStage::RelationshipId
                        }
                    }
                }
                EntryStage::RelationshipId => {
                    if !match_bytes(id.value.as_bytes(), shape.relationship.row.id.as_bytes(), b"", &mut self.offset, &mut remaining, "worksheet entry references a different relationship ID")? {
                        break;
                    }
                    EntryStage::RelationshipOrdinal
                }
                EntryStage::RelationshipOrdinal => {
                    let digits = id.value.strip_prefix("rId").ok_or("worksheet relationship identity is invalid")?;
                    let (used, status) = positive_decimal(&mut self.number, digits, remaining)?;
                    remaining -= used;
                    match status {
                        SheetIdStatus::Pending => break,
                        SheetIdStatus::Invalid => return Err("worksheet relationship identity is invalid"),
                        SheetIdStatus::Value(value) => {
                            self.result = Some(WorksheetAppendEntry {
                                location: self.location.result.ok_or("original worksheet append location is missing")?,
                                sheet_id: self.sheet_id.ok_or("worksheet sheetId is missing")?,
                                relationship_ordinal: usize::try_from(value).map_err(|_| "worksheet relationship identity is outside its range")?,
                                title_is_ascii: self.title.is_ascii().ok_or("worksheet title verification did not finish")?,
                            });
                            return Ok((maximum_work - remaining, self.result));
                        }
                    }
                }
            };
        }
        Ok((maximum_work - remaining, None))
    }
}

fn positive_decimal(cursor: &mut SheetIdCursor, digits: &str, grant: usize) -> Result<(usize, SheetIdStatus), &'static str> {
    if !matches!(digits.as_bytes().first(), Some(b'1'..=b'9')) {
        return Err("worksheet identity requires canonical positive decimal digits");
    }
    Ok(cursor.advance(digits, grant))
}

fn blank_document(document: &XmlDocument, namespace: &str) -> bool {
    if document.declaration.is_some() || document.doctype.is_some() || !document.prolog.is_empty() || !document.epilog.is_empty() {
        return false;
    }
    let Some(XmlNode::Element { name, attrs, children }) = document.root.as_ref() else { return false };
    let ([namespace_attr], [XmlNode::Element { name: data, attrs: data_attrs, children: data_children }]) =
        (attrs.as_slice(), children.as_slice()) else { return false };
    name == "worksheet" && namespace_attr.name == "xmlns" && namespace_attr.value == namespace
        && data == "sheetData" && data_attrs.is_empty() && data_children.is_empty()
}

/// 🧾 Verified original worksheet roster for an authored ASCII-title append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorksheetAppendRoster {
    pub entry: WorksheetAppendEntry,
    pub sheet_count: usize,
    pub last_sheet_child: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
enum RosterStage {
    #[default]
    Entry,
    Sheet,
    Title,
    IdAttribute,
    Id,
    Consume,
}

/// 📒 Checks the original roster for duplicate title or sheet identity without materializing it.
#[derive(Clone, Copy, Debug, Default)]
pub struct WorksheetAppendRosterCursor {
    stage: RosterStage,
    source: Option<(usize, usize)>,
    entry: WorksheetAppendEntryCursor,
    sheets: WorkbookSheetNameCursor,
    attribute: WorksheetAttributeCursor,
    number: SheetIdCursor,
    sheet_count: usize,
    last_sheet_child: Option<usize>,
    peer_offset: usize,
    title_offset: usize,
    result: Option<WorksheetAppendRoster>,
}

impl WorksheetAppendRosterCursor {
    /// ⏭ Checks one unchanged workbook and candidate. The authored title must be ASCII.
    pub fn advance(&mut self, root: &XmlNode, diff: &XlsxDiff, maximum_work: usize) -> Result<(usize, Option<WorksheetAppendRoster>), &'static str> {
        let source = (std::ptr::from_ref(root) as usize, std::ptr::from_ref(diff) as usize);
        if self.source.is_some_and(|held| held != source) {
            return Err("worksheet append roster source changed");
        }
        if maximum_work == 0 || self.result.is_some() {
            return Ok((0, self.result));
        }
        self.source = Some(source);
        let mut remaining = maximum_work;
        if matches!(self.stage, RosterStage::Entry) {
            let (used, ready) = self.entry.advance(root, diff, remaining)?;
            remaining -= used;
            let Some(entry) = ready else { return Ok((used, None)) };
            if !entry.title_is_ascii {
                return Err("worksheet append roster requires an ASCII authored title");
            }
            self.stage = RosterStage::Sheet;
        }
        let entry = self.entry.result.ok_or("authored worksheet entry is missing")?;
        let XmlNode::Element { children, .. } = root else { return Err("original workbook root is missing") };
        let sheets = children.get(entry.location.sheets_child).ok_or("original sheet list is missing")?;
        let shape = diff.worksheet_insert_shape().ok_or("worksheet insertion has unexpected edits")?;
        let XmlNode::Element { attrs, .. } = &shape.entry.item else { return Err("authored worksheet entry is missing") };
        let title = attrs.first().ok_or("authored worksheet title is missing")?.value.as_bytes();
        while remaining != 0 {
            self.stage = match self.stage {
                RosterStage::Entry => return Err("authored worksheet roster entry is incomplete"),
                RosterStage::Sheet => {
                    let (used, progress) = self.sheets.advance(root, sheets, entry.location.namespace, remaining)?;
                    remaining -= used;
                    match progress {
                        WorkbookSheetNameStep::Pending => break,
                        WorkbookSheetNameStep::Name { ordinal, .. } if ordinal == self.sheet_count => RosterStage::Title,
                        WorkbookSheetNameStep::Name { .. } => return Err("original worksheet order changed"),
                        WorkbookSheetNameStep::Complete => {
                            self.result = Some(WorksheetAppendRoster { entry, sheet_count: self.sheet_count, last_sheet_child: self.last_sheet_child });
                            return Ok((maximum_work - remaining, self.result));
                        }
                    }
                }
                RosterStage::Title => {
                    let (peer, _) = self.sheets.current(sheets).ok_or("original worksheet title is missing")?;
                    let Some(ch) = peer.get(self.peer_offset..).and_then(|remaining| remaining.chars().next()) else {
                        if self.peer_offset != peer.len() { return Err("original worksheet title changed"); }
                        if self.title_offset == title.len() { return Err("worksheet name already exists"); }
                        self.stage = RosterStage::IdAttribute;
                        continue;
                    };
                    remaining -= 1;
                    self.peer_offset += ch.len_utf8();
                    let mut matches = true;
                    for folded in ch.to_lowercase() {
                        if !folded.is_ascii() || title.get(self.title_offset).map(u8::to_ascii_lowercase) != Some(folded as u8) {
                            matches = false;
                            break;
                        }
                        self.title_offset += 1;
                    }
                    if matches { RosterStage::Title } else { RosterStage::IdAttribute }
                }
                RosterStage::IdAttribute => {
                    let peer = self.sheets.current_node(sheets).ok_or("original worksheet is missing")?;
                    let (used, complete) = self.attribute.advance_sheet_id(&[root, sheets, peer], remaining)?;
                    remaining -= used;
                    if !complete { break; }
                    if self.attribute.value(peer).is_some() { RosterStage::Id } else { RosterStage::Consume }
                }
                RosterStage::Id => {
                    let peer = self.sheets.current_node(sheets).ok_or("original worksheet is missing")?;
                    let id = self.attribute.value(peer).ok_or("original worksheet sheetId changed")?;
                    let (used, status) = self.number.advance(id, remaining);
                    remaining -= used;
                    match status {
                        SheetIdStatus::Pending => break,
                        SheetIdStatus::Invalid => return Err("original worksheet sheetId is invalid"),
                        SheetIdStatus::Value(value) if value == u64::from(entry.sheet_id) => return Err("worksheet sheetId is already in use"),
                        SheetIdStatus::Value(_) => RosterStage::Consume,
                    }
                }
                RosterStage::Consume => {
                    remaining -= 1;
                    self.last_sheet_child = self.sheets.current_child_index();
                    if !self.sheets.consume() { return Err("original worksheet disappeared"); }
                    self.sheet_count += 1;
                    self.attribute = WorksheetAttributeCursor::default();
                    self.number = SheetIdCursor::default();
                    self.peer_offset = 0;
                    self.title_offset = 0;
                    RosterStage::Sheet
                }
            };
        }
        Ok((maximum_work - remaining, None))
    }
}
