//! 🔗️ Paid original-source authentication for a worksheet link intent.

use super::open_link::{OpenLinkIntent, WindowSelection};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    inferences::hyperlink::{STRICT_HYPERLINK, TRANSITIONAL_HYPERLINK},
    snapshot::XlsxSnapshot,
    vocabulary::{REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, SML_NS_STRICT},
};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::{
    active_tab::{ActiveTabCursor, ActiveTabResult},
    exact_text::ExactTextCursor,
    hyperlink_area::{HyperlinkAreaCursor, HyperlinkAreaResult},
    hyperlink_entries::{HyperlinkEntriesCursor, HyperlinkEntryStatus},
    hyperlink_id::{HyperlinkIdCursor, HyperlinkIdResult},
    hyperlink_relationship::{HyperlinkRelationshipCursor, HyperlinkRelationshipResult},
    exact_attribute::{ExactAttributeCursor, ExactAttributeResult},
    sheet_visibility::{SheetVisibility, SheetVisibilityCursor},
    workbook_discovery::{WorkbookDiscoveryCursor, WorkbookDiscoveryStep},
    WorkbookRelationshipOwnerCursor, WorksheetPartCursor,
};
use semio_s_artifact_stdio_zip_opc::opc::RelationshipTargetCursor;

const PATH_BYTES: usize = 4096;

/// 🚦 One source-owned action step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenLinkSourceStep { Progress, Ready }

/// 🧭 Authenticates the selected sheet, complete hyperlink area and exact relationship.
pub struct OpenLinkSourceCursor {
    source: usize,
    intent: usize,
    selection: WindowSelection,
    area: ((u32, u32), (u32, u32)),
    workbook_path: [u8; PATH_BYTES],
    worksheet_path: [u8; PATH_BYTES],
    discovery: WorkbookDiscoveryCursor,
    active: ActiveTabCursor,
    active_value: Option<ActiveTabResult>,
    visibility: SheetVisibilityCursor,
    sheet_id: HyperlinkIdCursor,
    id_equal: ExactTextCursor,
    name_equal: ExactAttributeCursor,
    entry_phase: u8,
    entry_id: bool,
    entry_name: bool,
    seen_id: bool,
    seen_name: bool,
    matched: Option<usize>,
    matched_visible: bool,
    first_visible: Option<usize>,
    active_visible: bool,
    strict: bool,
    root_relationship: HyperlinkRelationshipCursor,
    duplicate_part: Option<WorksheetPartCursor>,
    workbook_owner: WorkbookRelationshipOwnerCursor,
    worksheet_relationship: HyperlinkRelationshipCursor,
    worksheet_target: RelationshipTargetCursor,
    worksheet_part: WorksheetPartCursor,
    entries: HyperlinkEntriesCursor,
    area_cursor: HyperlinkAreaCursor,
    link_id: HyperlinkIdCursor,
    worksheet_owner: WorkbookRelationshipOwnerCursor,
    hyperlink_relationship: HyperlinkRelationshipCursor,
    phase: u8,
}

impl OpenLinkSourceCursor {
    /// 🌱 Creates an empty cursor after the originating window is authenticated.
    pub fn new(intent: &OpenLinkIntent, selection: WindowSelection) -> Result<Self, &'static str> {
        let area = intent.area().ok_or("invalid hyperlink area")?;
        Ok(Self {
            source: 0, intent: 0, selection, area, workbook_path: [0; PATH_BYTES], worksheet_path: [0; PATH_BYTES],
            discovery: Default::default(), active: Default::default(), active_value: None, visibility: Default::default(), sheet_id: Default::default(),
            id_equal: Default::default(), name_equal: ExactAttributeCursor::sheet_name(), entry_phase: 0, entry_id: false, entry_name: false,
            seen_id: false, seen_name: false, matched: None, matched_visible: false, first_visible: None, active_visible: false, strict: false,
            root_relationship: Default::default(), duplicate_part: None, workbook_owner: Default::default(), worksheet_relationship: Default::default(), worksheet_target: Default::default(),
            worksheet_part: Default::default(), entries: Default::default(), area_cursor: Default::default(), link_id: Default::default(),
            worksheet_owner: Default::default(), hyperlink_relationship: Default::default(), phase: 0,
        })
    }

    fn same_source(&mut self, snapshot: &XlsxSnapshot, intent: &OpenLinkIntent) -> Result<(), &'static str> {
        let source = std::ptr::from_ref(snapshot) as usize;
        let command = std::ptr::from_ref(intent) as usize;
        if self.source == 0 { self.source = source; self.intent = command; }
        if self.source != source || self.intent != command { return Err("hyperlink original source changed"); }
        Ok(())
    }

    fn worksheet_root<'a>(&self, snapshot: &'a XlsxSnapshot) -> Result<&'a semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::XmlNode, &'static str> {
        let index = self.worksheet_part.part_index().ok_or("worksheet part missing")?;
        snapshot.xml_parts.get(index).and_then(|part| part.document.root.as_ref()).ok_or("worksheet root missing")
    }

    /// ⏭ Performs one paid unit against the same immutable snapshot and intent.
    pub fn advance(&mut self, snapshot: &XlsxSnapshot, intent: &OpenLinkIntent) -> Result<OpenLinkSourceStep, &'static str> {
        self.same_source(snapshot, intent)?;
        if self.phase == 0 {
            match self.discovery.status(snapshot, &self.workbook_path)? {
                WorkbookDiscoveryStep::NeedPathBytes(_) => return Err("workbook path exceeds hyperlink budget"),
                WorkbookDiscoveryStep::Progress => self.discovery.advance(snapshot, &mut self.workbook_path)?,
                WorkbookDiscoveryStep::Entry => {
                    let root = self.discovery.workbook_root(snapshot)?.ok_or("workbook root missing")?;
                    let namespace = self.discovery.workbook_namespace(snapshot)?.ok_or("workbook namespace missing")?;
                    self.strict = namespace == SML_NS_STRICT;
                    if self.active_value.is_none() {
                        if self.selection == WindowSelection::WorkbookDefault {
                            let (_, done) = self.active.advance(root, namespace, 1)?;
                            if done { self.active_value = self.active.result(); }
                            return Ok(OpenLinkSourceStep::Progress);
                        }
                        self.active_value = Some(ActiveTabResult::Fallback);
                        return Ok(OpenLinkSourceStep::Progress);
                    }
                    let (_, _, _) = self.discovery.entry(snapshot)?.ok_or("sheet entry missing")?;
                    let (root, sheets, sheet) = self.discovery.entry_ancestors(snapshot)?.ok_or("sheet entry missing")?;
                    if self.entry_phase == 0 {
                        let (_, done) = self.sheet_id.advance(&[root, sheets, sheet], self.strict, 1)?;
                        if done {
                            if self.sheet_id.result() != Some(HyperlinkIdResult::Ready) { return Err("worksheet relationship ID unavailable"); }
                            self.entry_phase = 1;
                        }
                    } else if self.entry_phase == 1 {
                        let id = self.sheet_id.id(&[root, sheets, sheet], self.strict).ok_or("sheet ID changed")?;
                        let (_, done) = self.id_equal.advance(id, &intent.sheet, 1)?;
                        if done { self.entry_id = self.id_equal.result().ok_or("sheet ID comparison missing")?; self.entry_phase = 2; }
                    } else if self.entry_phase == 2 {
                        let (_, done) = self.name_equal.advance(&[root, sheets, sheet], &intent.sheet_name, 1)?;
                        if done {
                            self.entry_name = match self.name_equal.result().ok_or("sheet name comparison missing")? {
                                ExactAttributeResult::Equal => true,
                                ExactAttributeResult::Different => false,
                                _ => return Err("worksheet name unavailable"),
                            };
                            self.entry_phase = 3;
                        }
                    } else if self.entry_phase == 3 {
                        let (_, done) = self.visibility.advance(&[root, sheets, sheet], 1)?;
                        if done { self.entry_phase = 4; }
                    } else {
                        let visibility = self.visibility.result().ok_or("sheet visibility missing")?;
                        if visibility == SheetVisibility::Invalid { return Err("invalid sheet visibility"); }
                        let ordinal = self.discovery.acknowledged();
                        let visible = visibility == SheetVisibility::Visible;
                        if visible && self.first_visible.is_none() { self.first_visible = Some(ordinal); }
                        if visible && matches!(self.active_value, Some(ActiveTabResult::Value(value)) if value as usize == ordinal) { self.active_visible = true; }
                        if self.entry_id {
                            if self.seen_id { return Err("duplicate worksheet relationship ID"); }
                            self.seen_id = true;
                        }
                        if self.entry_name {
                            if self.seen_name { return Err("duplicate worksheet name"); }
                            self.seen_name = true;
                        }
                        if self.entry_id && self.entry_name { self.matched = Some(ordinal); self.matched_visible = visible; }
                        self.discovery.acknowledge(snapshot)?;
                        self.visibility = Default::default(); self.sheet_id = Default::default(); self.id_equal = Default::default(); self.name_equal = ExactAttributeCursor::sheet_name();
                        self.entry_phase = 0; self.entry_id = false; self.entry_name = false;
                    }
                }
                WorkbookDiscoveryStep::Complete => {
                    let selected = match self.selection {
                        WindowSelection::Pinned | WindowSelection::Navigator => self.matched,
                        WindowSelection::WorkbookDefault => match self.active_value {
                            Some(ActiveTabResult::Value(value)) if self.active_visible => Some(value as usize),
                            _ => self.first_visible,
                        },
                    };
                    if !self.seen_id || !self.seen_name || !self.matched_visible || selected != self.matched || selected.is_none() {
                        return Err("displayed worksheet changed");
                    }
                    self.phase = 10;
                }
            }
        } else if self.phase == 10 {
            let (owner, relations) = snapshot.opc.relationships.as_rows().first().ok_or("package relationship owner missing")?;
            if !owner.is_empty() { return Err("package relationship owner changed"); }
            let index = self.discovery.workbook_relationship_index().ok_or("workbook relationship missing")?;
            let relation = relations.get(index).ok_or("workbook relationship changed")?;
            let kind = if self.strict { "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument" } else { "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" };
            let (_, done) = self.root_relationship.advance_internal(relations, &relation.id, kind, 1)?;
            if done {
                if self.root_relationship.result() != Some(HyperlinkRelationshipResult::Ready) { return Err("workbook relationship unavailable"); }
                self.phase = 11;
            }
        } else if self.phase == 11 {
            if self.duplicate_part.is_none() {
                let index = self.discovery.workbook_part_index().ok_or("workbook part missing")?;
                self.duplicate_part = WorksheetPartCursor::after_index(index);
                if self.duplicate_part.is_none() { return Err("workbook part index overflow"); }
            } else {
                let path = self.discovery.workbook_path(&self.workbook_path)?.ok_or("workbook path missing")?;
                let duplicate = self.duplicate_part.as_mut().ok_or("workbook part scan missing")?;
                let (_, done) = duplicate.advance(snapshot, path, 1);
                if done {
                    if duplicate.part_index().is_some() { return Err("duplicate workbook part"); }
                    self.duplicate_part = None;
                    self.phase = 1;
                }
            }
        } else if self.phase == 1 {
            let path = self.discovery.workbook_path(&self.workbook_path)?.ok_or("workbook path missing")?;
            let (_, done) = self.workbook_owner.advance(&snapshot.opc, path, 1);
            if done {
                if self.workbook_owner.index().is_none() { return Err("workbook relationship owner missing"); }
                self.phase = 2;
            }
        } else if self.phase == 2 {
            let index = self.workbook_owner.index().ok_or("workbook relationship owner missing")?;
            let (_, relations) = snapshot.opc.relationships.as_rows().get(index).ok_or("workbook relationship owner changed")?;
            let kind = if self.strict { REL_TYPE_WORKSHEET_STRICT } else { REL_TYPE_WORKSHEET };
            let (_, done) = self.worksheet_relationship.advance_internal(relations, &intent.sheet, kind, 1)?;
            if done {
                if self.worksheet_relationship.result() != Some(HyperlinkRelationshipResult::Ready) { return Err("worksheet relationship unavailable"); }
                self.phase = 3;
            }
        } else if self.phase == 3 {
            let index = self.workbook_owner.index().ok_or("workbook relationship owner missing")?;
            let (_, relations) = snapshot.opc.relationships.as_rows().get(index).ok_or("workbook relationship owner changed")?;
            let target = self.worksheet_relationship.target(relations).ok_or("worksheet target missing")?;
            let path = self.discovery.workbook_path(&self.workbook_path)?.ok_or("workbook path missing")?;
            if RelationshipTargetCursor::required_capacity(path, target) > self.worksheet_path.len() { return Err("worksheet path exceeds hyperlink budget"); }
            let mut work = 1;
            if self.worksheet_target.advance(path, target, &mut self.worksheet_path, &mut work) { self.phase = 4; }
        } else if self.phase == 4 {
            let range = self.worksheet_target.result_range(self.worksheet_path.len()).ok_or("worksheet path missing")?;
            let (_, done) = self.worksheet_part.advance(snapshot, &self.worksheet_path[range], 1);
            if done {
                let index = self.worksheet_part.part_index().ok_or("worksheet part missing")?;
                self.duplicate_part = WorksheetPartCursor::after_index(index);
                if self.duplicate_part.is_none() { return Err("worksheet part index overflow"); }
                self.phase = 12;
            }
        } else if self.phase == 12 {
            let range = self.worksheet_target.result_range(self.worksheet_path.len()).ok_or("worksheet path missing")?;
            let duplicate = self.duplicate_part.as_mut().ok_or("worksheet part scan missing")?;
            let (_, done) = duplicate.advance(snapshot, &self.worksheet_path[range], 1);
            if done {
                if duplicate.part_index().is_some() { return Err("duplicate worksheet part"); }
                self.duplicate_part = None;
                self.phase = 5;
            }
        } else if self.phase == 5 {
            let root = self.worksheet_root(snapshot)?;
            match self.entries.advance(root, 1)? {
                (_, HyperlinkEntryStatus::Progress) => {}
                (_, HyperlinkEntryStatus::Ambiguous) => return Err("duplicate hyperlink groups"),
                (_, HyperlinkEntryStatus::Complete) => {
                    if self.entries.remembered(root)?.is_none() { return Err("hyperlink source unavailable"); }
                    if self.entries.is_strict(root) != Some(self.strict) { return Err("worksheet dialect changed"); }
                    self.phase = 6;
                }
                (_, HyperlinkEntryStatus::Entry) => {
                    let (root, group, link) = self.entries.entry(root)?.ok_or("hyperlink entry missing")?;
                    let (_, done) = self.area_cursor.advance(&[root, group, link], self.area, 1)?;
                    if done {
                        match self.area_cursor.result().ok_or("hyperlink area missing")? {
                            HyperlinkAreaResult::Equal => self.entries.remember(root)?,
                            HyperlinkAreaResult::Ambiguous => return Err("ambiguous hyperlink reference"),
                            _ => {}
                        }
                        self.entries.acknowledge(root)?;
                        self.area_cursor = Default::default();
                    }
                }
            }
        } else if self.phase == 6 {
            let root = self.worksheet_root(snapshot)?;
            let (root, group, link) = self.entries.remembered(root)?.ok_or("hyperlink source unavailable")?;
            let (_, done) = self.link_id.advance(&[root, group, link], self.strict, 1)?;
            if done {
                if self.link_id.result() != Some(HyperlinkIdResult::Ready) { return Err("external hyperlink relationship missing"); }
                self.phase = 7;
            }
        } else if self.phase == 7 {
            let range = self.worksheet_target.result_range(self.worksheet_path.len()).ok_or("worksheet path missing")?;
            let (_, done) = self.worksheet_owner.advance(&snapshot.opc, &self.worksheet_path[range], 1);
            if done {
                if self.worksheet_owner.index().is_none() { return Err("worksheet relationship owner missing"); }
                self.phase = 8;
            }
        } else if self.phase == 8 {
            let root = self.worksheet_root(snapshot)?;
            let (root, group, link) = self.entries.remembered(root)?.ok_or("hyperlink source unavailable")?;
            let id = self.link_id.id(&[root, group, link], self.strict).ok_or("hyperlink relationship ID changed")?;
            let index = self.worksheet_owner.index().ok_or("worksheet relationship owner missing")?;
            let (_, relations) = snapshot.opc.relationships.as_rows().get(index).ok_or("worksheet relationship owner changed")?;
            let kind = if self.strict { STRICT_HYPERLINK } else { TRANSITIONAL_HYPERLINK };
            let (_, done) = self.hyperlink_relationship.advance(relations, id, kind, 1)?;
            if done {
                if self.hyperlink_relationship.result() != Some(HyperlinkRelationshipResult::Ready) { return Err("hyperlink target unavailable"); }
                self.phase = 9;
            }
        }
        Ok(if self.phase == 9 { OpenLinkSourceStep::Ready } else { OpenLinkSourceStep::Progress })
    }

    /// 🔗 Borrows the authenticated current target after every source stage completed.
    pub fn target<'a>(&self, snapshot: &'a XlsxSnapshot) -> Option<&'a str> {
        if self.phase != 9 || self.source != std::ptr::from_ref(snapshot) as usize { return None; }
        let index = self.worksheet_owner.index()?;
        let (_, relations) = snapshot.opc.relationships.as_rows().get(index)?;
        self.hyperlink_relationship.target(relations)
    }
}
