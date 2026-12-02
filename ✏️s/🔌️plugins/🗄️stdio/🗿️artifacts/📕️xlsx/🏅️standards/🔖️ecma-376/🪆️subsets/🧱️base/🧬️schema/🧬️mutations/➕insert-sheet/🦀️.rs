//! ➕️ `insert-sheet` — authored as its own mutation leaf. It builds its own sparse diff and concrete inverse from its payload and reads of `base`; every identifier the new
//! sheet needs (`sheetId`, relationship id, part path) is minted by the gesture ([`InsertSheet::minted`]) and travels in the payload's `slot`.

use super::*;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct InsertSheet {
    pub sheet: XlsxSheet,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub slot: Option<XlsxSheetSlot>,
}

/// 🧩️ Everything the workbook holds for one sheet beyond its typed cells: the `sheet` entry's attributes, the workbook relationship to the worksheet part, the part itself and
/// the relationships that part owns. A slot is written verbatim, so a removed sheet returns exactly as it stood.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct XlsxSheetSlot {
    pub attrs: Vec<XmlAttr>,
    pub relationship: semio_s_artifact_stdio_zip::opc::OpcRelationship,
    pub part_path: String,
    pub content_type: String,
    pub document: semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument,
    pub part_relationships: Vec<semio_s_artifact_stdio_zip::opc::OpcRelationship>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub workbook_metadata: Vec<XlsxSheetMetadata>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<XlsxSheetPlacement>,
}

/// 📍️ Original physical positions and content-type override of a removed sheet.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct XlsxSheetPlacement {
    pub sheet_child_index: usize,
    pub relationship_index: usize,
    pub part_index: usize,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub override_index: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub override_content_type: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub owner_index: Option<usize>,
}

/// 🧾️ Exact before and after metadata for the inverse of a sheet removal.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct XlsxSheetMetadata {
    pub index: usize,
    pub before: XmlNode,
    pub after: XmlNode,
}

impl InsertSheet {
    /// 🪪️ The insert a gesture builds for the typed `sheet`: it mints the sheet's slot (next free `sheetId`, relationship id and part path) against `base` ONCE and
    /// carries it, so applying the insert never derives anything.
    pub fn minted(base: &XlsxSnapshot, sheet: XlsxSheet, index: Option<usize>) -> Result<Self, String> {
        let slot = canonical_edit::mint_sheet_slot(base, &sheet)?;
        Ok(Self { sheet, index, slot: Some(slot) })
    }
}

impl protocol::MutationKind<XlsxSnapshot, XlsxMutation> for InsertSheet {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "insert", entity: "sheet", kind: "insert-sheet", record: "InsertSheet" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Insert sheet", "Arbeitsblatt einfügen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl protocol::ColdMutationKind<XlsxSnapshot, XlsxMutation> for InsertSheet {
    fn diff(&self, base: &XlsxSnapshot) -> protocol::MutationOutcome<XlsxDiff> {
        plan_outcome(recalculation::sheet_plan(base, recalculation::SheetChange::Insert { sheet: self.sheet.clone(), index: self.index, slot: self.slot.clone() }, false))
    }
    fn inverse(&self, base: &XlsxSnapshot) -> Result<Vec<XlsxMutation>, semio_framework_value::ValueError> {
        Ok(plan_inverse(canonical_edit::insert_sheet_plan(base, &self.sheet, self.index, self.slot.as_ref())))
    }
}
//#endregion 🔖️Payload
