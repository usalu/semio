//! 🧬️ XlsxMutation — document mutation dispatch. Every variant's `diff()` is handcrafted (never
//! apply-and-capture) and every variant's `inverse()` is handcrafted, key/index-aware.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use xlsx_model::{diff::XlsxDiff, snapshot::{XlsxCellValue, XlsxSheet, XlsxSnapshot}};

#[cfg(any(test, feature = "testkit"))]
use xlsx_model::snapshot::{XlsxCell, XlsxWorkbook};
use protocol::{ColdMutation, Mutation};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
#[cfg(any(test, feature = "testkit"))]
use semio_s_artifact_stdio_zip::opc::OpcRelationship;
#[cfg(any(test, feature = "testkit"))]
use semio_s_artifact_stdio_zip::opc::OpcTargetMode;

//#region 🔖️Mutations
#[path = "➕️insert-cell/🦀️.rs"]
pub mod insert_cell;
#[path = "✍️set-cell/🦀️.rs"]
pub mod set_cell;
#[path = "🔢️set-numeric-cells/🦀️.rs"]
pub mod set_numeric_cells;
#[path = "🧽️remove-cell/🦀️.rs"]
pub mod remove_cell;
#[path = "🔁️restore-shared-formula/🦀️.rs"]
pub mod restore_shared_formula;
#[path = "🧭️canonical-edit/🦀️.rs"]
mod canonical_edit;
pub mod opc_layer {
    //! 🔗️ The XLSX OPC mutation helpers.

    use super::*;
    pub use semio_s_artifact_stdio_xlsx_base_opc_diff::{content_type_write_diff, relationship_write_diff, with_package};
    pub(crate) use semio_s_artifact_stdio_xlsx_base_opc_diff::{content_type_at, content_type_removal_diff, outcome, relationship_at, relationship_removal_diff};

    /// 🧪️ The package of `snapshot` with an external root relationship `rIdDemoExternal` and an unused extension default `zzdemo` added: the entries the demo cases remove.
    #[cfg(any(test, feature = "testkit"))]
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    pub fn with_demo_entries(mut snapshot: XlsxSnapshot) -> XlsxSnapshot {
        let external = OpcRelationship { id: "rIdDemoExternal".into(), rel_type: "http://example.invalid/relationships/demo".into(), target: "https://example.invalid/demo".into(), target_mode: OpcTargetMode::External };
        let owned: Vec<OpcRelationship> = snapshot.opc.relationships.relationships("").into_iter().flatten().cloned().chain(std::iter::once(external)).collect();
        snapshot.opc.relationships.replace_owner(String::new(), owned);
        snapshot.opc.content_types.defaults.push(("zzdemo".into(), "application/x-semio-demo".into()));
        snapshot
    }

    /// 🧪️ One representative case per OPC-layer kind, in declaration order, valid on a fixture carrying [`with_demo_entries`].
    #[cfg(any(test, feature = "testkit"))]
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    pub fn demo_cases() -> Vec<XlsxMutation> {
        vec![
            XlsxMutation::SetRelationship(set_relationship::SetRelationship { owner: String::new(), id: "rIdDemoAdded".into(), rel_type: "http://example.invalid/relationships/added".into(), target: "https://example.invalid/added".into(), external: true, index: Some(0) }),
            XlsxMutation::RemoveRelationship(remove_relationship::RemoveRelationship { owner: String::new(), id: "rIdDemoExternal".into() }),
            XlsxMutation::SetContentType(set_content_type::SetContentType { is_override: false, name: "zzadded".into(), content_type: "application/x-semio-demo".into(), index: Some(0) }),
            XlsxMutation::RemoveContentType(remove_content_type::RemoveContentType { is_override: false, name: "zzdemo".into() }),
        ]
    }
}
#[path = "📎set-relationship/🦀️.rs"]
pub mod set_relationship;
#[path = "🧷remove-relationship/🦀️.rs"]
pub mod remove_relationship;
#[path = "📇set-content-type/🦀️.rs"]
pub mod set_content_type;
#[path = "🧺remove-content-type/🦀️.rs"]
pub mod remove_content_type;
use canonical_edit::XlsxPlan;
pub mod cell_address {
    use super::xlsx_inferences;
    pub use xlsx_inferences::cell_address::array_groups;
    pub use xlsx_inferences::cell_address::{addressed_cell_mut, resolve_xlsx_cell_address, resolve_xlsx_cell_vacancy_address, resolve_xlsx_worksheet_address, validate_cell_edit_worksheet_location, xlsx_cell_address, xlsx_cell_address_at_path, xlsx_cell_target_revision, xlsx_cell_vacancy_address, xlsx_worksheet_address, xlsx_worksheet_part_path, ResolvedXlsxCellAddress, ResolvedXlsxWorksheetAddress, XlsxCellAddress, XlsxCellPlacement, XlsxCellVacancyAddress, XlsxWorksheetAddress, XlsxWorksheetAuthority, WorkbookRelationshipCursor, WorksheetRelationshipCursor, WorksheetPartCursor, WorksheetAttributeCursor, WorksheetAddressCursor, WorksheetAddressStatus, WorksheetAddressStorage, WorksheetDiscoveryStatus, WorksheetScratchFailure, WorksheetScratchPhase, WorksheetScratchSelection, XLSX_MAX_COLUMN, XLSX_MAX_ROW};
    pub(crate) use xlsx_inferences::cell_address::{addressed_cell_scope, addressed_worksheet_scope, cell_address_in, cell_address_in_view, scoped_node_at_path, worksheet_address_in, worksheet_address_in_view};
    pub use semio_s_artifact_stdio_zip::opc::RelationshipTargetCursor;
    pub use xlsx_inferences::cell_address::worksheet_cells;
}

#[path = "🧮️recalculation/🦀️.rs"]
pub mod recalculation;
#[path = "🧮️update-array-formula/🦀️.rs"]
pub mod update_array_formula;
#[path = "🧮️replace-array-cells/🦀️.rs"]
pub mod replace_array_cells;
#[path = "🧮️create-array-formula/🦀️.rs"]
pub mod create_array_formula;
#[path = "🧮️set-array-anchor/🦀️.rs"]
pub mod set_array_anchor;
#[path = "🔁️calculation-properties/🦀️.rs"]
pub mod calculation_properties;

pub use semio_s_artifact_stdio_xlsx_base_retained_insert as retained_insert;

pub mod retained_source {
    //! 🧵️ Paid projections from the exact authored scalar insertion mutation.

    use super::{XlsxCellValue, XlsxMutation, cell_address::XlsxCellVacancyAddress};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, ValueError, retained_clone::RetainedCloneRef};
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

    /// 📏️ Quotes the original insertion-address projection.
    pub fn insert_address_demand() -> semio_framework_value::RetirementDemand { RetainedCloneRef::<XlsxMutation>::projection_demand::<XlsxCellVacancyAddress>() }
    /// 📏️ Quotes the original authored-value projection.
    pub fn insert_value_demand() -> semio_framework_value::RetirementDemand { RetainedCloneRef::<XlsxMutation>::projection_demand::<XlsxCellValue>() }
    /// 📏️ Quotes the original optional exact-node projection.
    pub fn insert_node_demand() -> semio_framework_value::RetirementDemand { RetainedCloneRef::<XlsxMutation>::projection_demand::<Option<XmlNode>>() }

    /// 📍️ Projects the exact revision-bound vacancy from the original insertion mutation.
    pub fn project_insert_address<'a>(source: RetainedCloneRef<'a, XlsxMutation>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XlsxCellVacancyAddress>, RetainedCloneProgress)>> {
        source.project_paid(0, 1, maximum_work, grant, |mutation| RetainedWorkOutcome { result: match mutation { XlsxMutation::InsertCell(insert) => Ok(&insert.address), _ => Err(ValueError::invariant("mutation is not a scalar insertion")) }, work: 1 })
    }
    /// 🔢️ Projects the exact authored value without cloning or mutating it.
    pub fn project_insert_value<'a>(source: RetainedCloneRef<'a, XlsxMutation>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XlsxCellValue>, RetainedCloneProgress)>> {
        source.project_paid(1, 1, maximum_work, grant, |mutation| RetainedWorkOutcome { result: match mutation { XlsxMutation::InsertCell(insert) => Ok(&insert.value), _ => Err(ValueError::invariant("mutation is not a scalar insertion")) }, work: 1 })
    }
    /// 🌿️ Projects the original exact-node option so authored and verbatim paths remain distinct.
    pub fn project_insert_node<'a>(source: RetainedCloneRef<'a, XlsxMutation>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, Option<XmlNode>>, RetainedCloneProgress)>> {
        source.project_paid(2, 1, maximum_work, grant, |mutation| RetainedWorkOutcome { result: match mutation { XlsxMutation::InsertCell(insert) => Ok(&insert.node), _ => Err(ValueError::invariant("mutation is not a scalar insertion")) }, work: 1 })
    }

    /// 🪪️ Binds numeric insertion selection to the actual mutation vocabulary.
    impl super::retained_insert::ScalarNumericMutationSource for XlsxMutation {
        fn scalar_numeric_fields(&self) -> Option<(&XlsxCellVacancyAddress, &XlsxCellValue, &Option<XmlNode>)> {
            match self { XlsxMutation::InsertCell(insert) if insert.node.is_none() && super::retained_insert::ScalarNumericText::supports(&insert.value) => Some((&insert.address, &insert.value, &insert.node)), _ => None }
        }
    }
    pub use super::retained_insert::{ScalarInsertSelection, ScalarOriginalInputs};
}
#[path = "↩️retained-inverse/🦀️.rs"]
pub mod retained_inverse;
#[path = "📥️insert-shared-string/🦀️.rs"]
pub mod insert_shared_string;
#[path = "➕insert-sheet/🦀️.rs"]
pub mod insert_sheet;
/// 📐️ Typed content mutation for `stdio.xlsx`. It addresses sheets by NAME (identity), cells by revision-bound
/// canonical addresses, and shared strings by index. Every leaf builds its own sparse diff and concrete inverse.
//#region 🔖️Leaves

#[path = "📤️remove-shared-string/🦀️.rs"]
pub mod remove_shared_string;
#[path = "➖remove-sheet/🦀️.rs"]
pub mod remove_sheet;
#[path = "↕️move-sheet/🦀️.rs"]
pub mod move_sheet;
#[path = "🏷️rename-sheet/🦀️.rs"]
pub mod rename_sheet;
#[path = "🧊️set-worksheet-pane/🦀️.rs"]
pub mod set_worksheet_pane;

#[path = "🔤️set-shared-string/🦀️.rs"]
pub mod set_shared_string;
//#endregion 🔖️Leaves

/// 📐️ Typed mutation for this subset. `#[derive(dsl::Mutations)]` requires
/// every variant to wrap exactly one leaf payload and a unit variant wraps none.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = XlsxSnapshot, diff = XlsxDiff, schema = "XlsxMutation", reference = XlsxSnapshot, reference_diff = XlsxDiff)]
#[value(tag = "mutation", rename_all = "camelCase")]
pub enum XlsxMutation {
    /// ➕️ Inserts a brand-new sheet (possibly pre-populated with cells).
    InsertSheet(insert_sheet::InsertSheet),
    /// ➖️ Removes the sheet named `name`.
    RemoveSheet(remove_sheet::RemoveSheet),
    /// 🏷️ Renames the sheet named `name` to `new_name` (a remove-old+add-new at the diff level —
    /// `name` is the sheet's identity, see the snapshot module's doc comment).
    RenameSheet(rename_sheet::RenameSheet),
    /// ↕️ Moves the sheet named `name` to the zero-based position `index`.
    MoveSheet(move_sheet::MoveSheet),
    /// ✍️ Replaces one revision-bound canonical SpreadsheetML cell value.
    SetCell(set_cell::SetCell),
    /// 🔢️ Replaces existing numeric text on one revision-bound worksheet.
    SetNumericCells(set_numeric_cells::SetNumericCells),
    /// 🧊️ Changes or restores the revision-bound frozen pane of a worksheet.
    SetWorksheetPane(set_worksheet_pane::SetWorksheetPane),
    /// ➕️ Inserts one cell into a revision-bound canonical SpreadsheetML vacancy.
    InsertCell(insert_cell::InsertCell),
    /// ➖️ Removes the cell at `(row, col)` in sheet `sheet_name`.
    RemoveCell(remove_cell::RemoveCell),
    /// ➕️ Appends a new shared string.
    InsertSharedString(insert_shared_string::InsertSharedString),
    /// ➖️ Removes the shared string at `index`.
    RemoveSharedString(remove_shared_string::RemoveSharedString),
    /// ✍️ Replaces the shared string at `index`.
    SetSharedString(set_shared_string::SetSharedString),
    /// 📎 Writes one relationship of an owner part (inserted at `index`, or changed in place).
    SetRelationship(set_relationship::SetRelationship),
    /// 🧷 Removes one relationship of an owner part.
    RemoveRelationship(remove_relationship::RemoveRelationship),
    /// 📇 Writes one `[Content_Types].xml` entry (inserted at `index`, or changed in place).
    SetContentType(set_content_type::SetContentType),
    /// 🧺 Removes one `[Content_Types].xml` entry.
    RemoveContentType(remove_content_type::RemoveContentType),
    /// 🔁️ Updates the calculation properties of the workbook.
    SetCalculationProperties(calculation_properties::SetCalculationProperties),
    /// 🧮️ Atomically replaces every selected cell of an array group.
    ReplaceArrayCells(replace_array_cells::ReplaceArrayCells),
    /// 🧮️ Rewrites an array anchor or invalidates all its member caches atomically.
    UpdateArrayFormula(update_array_formula::UpdateArrayFormula),
    /// ➕️ Creates an array group on a vacant rectangle.
    CreateArrayFormula(create_array_formula::CreateArrayFormula),
    /// 🔁️ Restores a shared formula group atomically.
    RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula),
    /// 📍 Sets or removes the exact array anchor authored by a worksheet creation.
    SetArrayAnchor(set_array_anchor::SetArrayAnchor),
}
dsl::original_pack_value_operation_receiving!(XlsxMutation);
#[path = "retained-relationship.rs"]
mod retained_relationship;

mod history_target {
    //! 🎯️ Borrowed conflict paths for the XLSX mutation vocabulary.

    use super::XlsxMutation;
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use std::io::Write;
    use store::{ArtifactOperationTargets, ArtifactOperationWire, ArtifactPersistedOperation};

    struct ConflictPath<'a> {
        prefix: [&'a str; 4],
        indices: &'a [usize],
        vacancy: Option<(usize, usize)>,
    }

    impl<'a> ConflictPath<'a> {
        fn worksheet(part: &'a str, indices: &'a [usize], vacancy: Option<(usize, usize)>) -> Self {
            Self { prefix: ["xmlParts", part, "document", "root"], indices, vacancy }
        }

        fn package(prefix: [&'a str; 4]) -> Self {
            Self { prefix, indices: &[], vacancy: None }
        }

        fn len(&self) -> usize {
            self.prefix.len() + self.indices.len() + self.vacancy.map_or(0, |_| 2)
        }

        fn with_segment<T>(&self, index: usize, read: impl FnOnce(&[u8]) -> Result<T, ValueError>) -> Result<T, ValueError> {
            if let Some(segment) = self.prefix.get(index) {
                return read(segment.as_bytes());
            }
            let index = index - self.prefix.len();
            let value = if let Some(value) = self.indices.get(index) {
                *value
            } else {
                match (self.vacancy, index - self.indices.len()) {
                    (Some((row, _)), 0) => row,
                    (Some((_, column)), 1) => column,
                    _ => return Err(absent_segment()),
                }
            };
            let mut scratch = [0; 3 * size_of::<usize>()];
            let mut writer = std::io::Cursor::new(&mut scratch[..]);
            write!(writer, "{value}").map_err(|_| ValueError::invariant("XLSX conflict coordinate exceeded its fixed scratch"))?;
            let length = writer.position() as usize;
            read(&scratch[..length])
        }
    }

    fn absent_segment() -> ValueError {
        ValueError::literal(ValueRefusalKind::InvalidValue, "XLSX conflict path segment is absent")
    }

    impl ArtifactPersistedOperation for XlsxMutation {
        fn install_persisted_receiving(wire: ArtifactOperationWire<Self>) -> ArtifactOperationWire<Self> {
            Self::install_original_history_wire(wire)
        }
    }

    impl XlsxMutation {
        /// 🎒️ The mounted XLSX profiles share the original Pack Value receiver and authored target.
        pub fn install_original_history_wire(wire: ArtifactOperationWire<Self>) -> ArtifactOperationWire<Self> {
            wire.with_original_pack_value_receiving().with_original_target(Self::original_conflict_target)
        }

        fn conflict_path(&self) -> Option<ConflictPath<'_>> {
            use XlsxMutation::*;
            Some(match self {
                ReplaceArrayCells(operation) => ConflictPath::worksheet(&operation.worksheet.part_path, &[], None),
                UpdateArrayFormula(operation) => ConflictPath::worksheet(&operation.address.part_path, &[], None),
                RestoreSharedFormula(operation) => {
                    let part = operation.set_anchor.as_ref().map(|anchor| &anchor.address.part_path).or_else(|| operation.insert_anchor.as_ref().map(|anchor| &anchor.address.worksheet.part_path))?;
                    ConflictPath::worksheet(part, &[], None)
                }
                SetArrayAnchor(operation) => ConflictPath::worksheet(&operation.worksheet.part_path, &[], None),
                SetNumericCells(operation) => ConflictPath::worksheet(&operation.worksheet.part_path, &[], None),
                SetWorksheetPane(operation) => ConflictPath::worksheet(&operation.worksheet.part_path, &[], None),
                CreateArrayFormula(_) => return None,
                SetCell(operation) => ConflictPath::worksheet(&operation.address.part_path, &operation.address.node_path, None),
                RemoveCell(operation) => ConflictPath::worksheet(&operation.address.part_path, &operation.address.node_path, None),
                InsertCell(operation) => {
                    let address = &operation.address;
                    ConflictPath::worksheet(&address.worksheet.part_path, &address.worksheet.node_path, Some((address.row as usize, address.column as usize)))
                }
                SetRelationship(operation) => ConflictPath::package(["opc", "relationships", &operation.owner, &operation.id]),
                RemoveRelationship(operation) => ConflictPath::package(["opc", "relationships", &operation.owner, &operation.id]),
                SetContentType(operation) => ConflictPath::package(["opc", "contentTypes", content_type_list(operation.is_override), &operation.name]),
                RemoveContentType(operation) => ConflictPath::package(["opc", "contentTypes", content_type_list(operation.is_override), &operation.name]),
                SetCalculationProperties(operation) => ConflictPath::package(["xmlParts", &operation.part_path, "document", "calcPr"]),
                InsertSheet(_) | RemoveSheet(_) | RenameSheet(_) | MoveSheet(_) | InsertSharedString(_) | RemoveSharedString(_) | SetSharedString(_) => return None,
            })
        }

        /// 🧭️ Lends the original mutation's conflict path to the document store.
        pub fn original_conflict_target(&self) -> Option<&dyn ArtifactOperationTargets> {
            self.conflict_path().map(|_| self as &dyn ArtifactOperationTargets)
        }
    }

    fn content_type_list(is_override: bool) -> &'static str {
        if is_override { "overrides" } else { "defaults" }
    }

    impl ArtifactOperationTargets for XlsxMutation {
        fn len(&self) -> usize {
            self.conflict_path().map_or(0, |path| path.len())
        }

        fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
            self.conflict_path().ok_or_else(absent_segment)?.with_segment(index, |segment| Ok(segment.len()))
        }

        fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
            self.conflict_path().ok_or_else(absent_segment)?.with_segment(index, |segment| {
                let rest = segment.get(offset..).ok_or_else(absent_segment)?;
                let copied = rest.len().min(output.len());
                output[..copied].copy_from_slice(&rest[..copied]);
                Ok(copied)
            })
        }
    }
}

/// 🧾️ Kebab-case spelling of every `XlsxMutation` variant, in declaration order — the exhaustive
/// mutation catalog `xlsx-ecma-376-base` (`../../🔣️oracle.json`) is measured against
/// this exact list. `kinds_match_enum_and_catalog` proves it never drifts from either side.
pub const KINDS: &[&str] = &["insert-sheet", "remove-sheet", "rename-sheet", "move-sheet", "set-cell", "set-numeric-cells", "set-worksheet-pane", "insert-cell", "remove-cell", "insert-shared-string", "remove-shared-string", "set-shared-string", "set-relationship", "remove-relationship", "set-content-type", "remove-content-type", "set-calculation-properties", "replace-array-cells", "update-array-formula", "create-array-formula", "restore-shared-formula", "set-array-anchor"];
//#endregion 🔖️Mutations

//#region 🔖️Apply
/// ▶️ Applies `mutation` to `snapshot` through its own diff — the diff is the single semantics source, never a separate imperative apply path.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
#[cfg(any(test, feature = "testkit"))]
pub fn apply_xlsx_mutation(snapshot: &mut XlsxSnapshot, mutation: &XlsxMutation) -> protocol::MutationOutcome<XlsxDiff> {
    let outcome = ::semio_os_kernel::ColdMutation::diff(mutation, snapshot);
    match protocol::apply_diff_cold(outcome.diff(), snapshot) {
        Ok(next) => {
            *snapshot = next;
            outcome
        }
        Err(error) => protocol::MutationOutcome::fatal(error.code, error.message, error.target).absorb_messages(outcome.messages().to_vec()),
    }
}
//#endregion 🔖️Apply

//#region 🔖️MutationTrait
/// 🧾️ The outcome of a prepared plan: its compact diff, or the refusal naming why it cannot be built.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn plan_outcome(plan: Result<XlsxPlan, String>) -> protocol::MutationOutcome<XlsxDiff> {
    match plan {
        Ok(plan) => protocol::MutationOutcome::new(plan.diff),
        Err(message) => protocol::MutationOutcome::error("mutation.target-mismatch", message, ["xmlParts"]),
    }
}

/// ↩️ The concrete inverse of a prepared plan; a refused plan has nothing to undo.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn plan_inverse(plan: Result<XlsxPlan, String>) -> Vec<XlsxMutation> {
    plan.map(|plan| plan.inverse).unwrap_or_default()
}
pub use semio_s_artifact_stdio_xlsx_base_opc_diff::{insert_xml_part_diff, remove_xml_part_diff, retarget_attribute_values_diff, retype_xml_part_diff, root_attribute_diff, xml_part_positions};

/// 🧾️ The diff that applies one XML `root` edit to each named part: `edits` pairs a part path with the root diff it takes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn root_edits_diff(edits: Vec<(String, semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff)>) -> XlsxDiff {
    canonical_edit::modified_parts(edits.into_iter().map(|(key, root)| (key, semio_s_artifact_stdio_xml::schema::diff::XmlDiff { root: Some(root), ..Default::default() })).collect())
}

//#endregion 🔖️MutationTrait

//#region 🔖️DemoCases
/// 🧪️ FG-wave: representative `XlsxSnapshot`/`XlsxMutation` fixtures -- the single source of
/// truth reused by this file's own `mutation_diff_law`/`inverse_law`/`op_text_binary_roundtrip_law`
/// tests below AND by `⚙️engine/🦀️.rs`'s `ops_grammar_conformance_law`/`protocol_walk_law`
/// conformance tests, same shape docx's own `demo_mutation_cases()` establishes (this wave's OPC
/// pattern-setter). Promoted from the former test-only `fixture`/`sweep_a`/`sweep_b`/
/// `sample_mutations` (the last renamed for the same convention).
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn fixture() -> XlsxSnapshot {
    opc_layer::with_demo_entries(xlsx_model::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }] }, XlsxSheet { name: "Sheet2".into(), cells: vec![] }],
        shared_strings: vec!["hello".into()],
    }))
}

//#region 🔖️Fixtures
/// 📦️ Content type of the sweep fixtures' binary OPC parts.
#[cfg(any(test, feature = "testkit"))]
const SWEEP_BINARY_CONTENT_TYPE: &str = "application/octet-stream";

/// 🌱 `sweep_a`/`sweep_b`: differ in EVERY lane the snapshot carries. The authoritative XML parts
/// (built by `build_minimal_xlsx` from each workbook): the workbook part (sheet `toDrop` replaced by
/// `added`), the `toModify` worksheet (cells removed + modified + added), the shared-string table
/// (index-keyed, a different length on each side, so `a -> b` removes + modifies and `b -> a` adds +
/// modifies). The lossless OPC lane: binary parts (one removed, one modified in bytes AND content type,
/// one added), a content-type default and overrides, and part-owned relationships (one owner removed,
/// one modified, one added — the added one External).
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn sweep_a() -> XlsxSnapshot {
    let mut snapshot = xlsx_model::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet { name: "toModify".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }, XlsxCell { row: 2, col: 0, value: XlsxCellValue::Boolean(false) }] },
            XlsxSheet { name: "stay".into(), cells: vec![] },
            XlsxSheet { name: "toDrop".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] },
        ],
        shared_strings: vec!["keep".into(), "toModify".into(), "toRemove".into()],
    });
    snapshot.opc.content_types.set_default("bin", SWEEP_BINARY_CONTENT_TYPE);
    snapshot.opc.set_part("xl/media/toModify.bin", SWEEP_BINARY_CONTENT_TYPE, b"old".to_vec());
    snapshot.opc.set_part("xl/media/toRemove.bin", SWEEP_BINARY_CONTENT_TYPE, b"gone".to_vec());
    snapshot.opc.relationships.replace_owner("xl/media/toModify.bin".into(), vec![OpcRelationship { id: "rId1".into(), rel_type: "http://example/sweep".into(), target: "old.bin".into(), target_mode: OpcTargetMode::Internal }]);
    snapshot.opc.relationships.replace_owner("xl/media/toRemove.bin".into(), vec![OpcRelationship { id: "rId1".into(), rel_type: "http://example/sweep".into(), target: "gone.bin".into(), target_mode: OpcTargetMode::Internal }]);
    snapshot.opc.parts.sort_by(|left, right| left.path.cmp(&right.path));
    snapshot
}

#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn sweep_b() -> XlsxSnapshot {
    let mut snapshot = xlsx_model::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet {
                name: "toModify".into(),
                cells: vec![
                    XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) },
                    XlsxCell { row: 3, col: 0, value: XlsxCellValue::Formula { expr: "SUM(A1:A2)".into(), cached: Some(Box::new(XlsxCellValue::Number(3.0))) } },
                ],
            },
            XlsxSheet { name: "stay".into(), cells: vec![] },
            XlsxSheet { name: "added".into(), cells: vec![XlsxCell { row: 1, col: 1, value: XlsxCellValue::InlineString("brand new".into()) }] },
        ],
        shared_strings: vec!["keep".into(), "toModify-changed".into()],
    });
    snapshot.opc.content_types.set_default("bin", SWEEP_BINARY_CONTENT_TYPE);
    snapshot.opc.content_types.set_default("dat", SWEEP_BINARY_CONTENT_TYPE);
    snapshot.opc.set_part("xl/media/toModify.bin", "application/x-semio-sweep", b"new".to_vec());
    snapshot.opc.set_part("xl/media/added.dat", SWEEP_BINARY_CONTENT_TYPE, b"fresh".to_vec());
    snapshot.opc.relationships.replace_owner("xl/media/toModify.bin".into(), vec![OpcRelationship { id: "rId1".into(), rel_type: "http://example/sweep".into(), target: "new.bin".into(), target_mode: OpcTargetMode::Internal }]);
    snapshot.opc.relationships.replace_owner("xl/media/added.dat".into(), vec![OpcRelationship { id: "rId1".into(), rel_type: "http://example/sweep".into(), target: "added.bin".into(), target_mode: OpcTargetMode::External }]);
    snapshot.opc.parts.sort_by(|left, right| left.path.cmp(&right.path));
    snapshot
}
//#endregion 🔖️Fixtures

/// 🧪️ The demo cases proper -- one representative `XlsxMutation` per variant.
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_mutation_cases() -> Vec<XlsxMutation> {
    let base = fixture();
    let address = cell_address::xlsx_cell_address(&base, "Sheet1", 1, 0).expect("fixture cell address");
    let vacancy = cell_address::xlsx_cell_vacancy_address(&base, "Sheet1", 2, 1).expect("fixture cell vacancy address");
    vec![
        XlsxMutation::InsertSheet(insert_sheet::InsertSheet::minted(&base, XlsxSheet { name: "x".into(), cells: vec![] }, None).expect("the gesture mints the sheet slot")),
        XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: "Sheet2".into() }),
        XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: "Sheet2".into(), new_name: "Renamed".into() }),
        XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: "Sheet2".into(), index: 0 }),
        XlsxMutation::SetCell(set_cell::SetCell { address, value: XlsxCellValue::Boolean(true), node: None }),
        XlsxMutation::InsertCell(insert_cell::InsertCell { address: vacancy, value: XlsxCellValue::InlineString("created".into()), node: None }),
        XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: cell_address::xlsx_cell_address(&base, "Sheet1", 1, 0).expect("fixture cell address"), keep_row: false }),
        XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "z".into(), index: None, node: None }),
        XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: 0 }),
        XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 0, value: "y".into(), node: None }),
    ]
    .into_iter()
    .chain(opc_layer::demo_cases())
    .collect()
}
//#endregion 🔖️DemoCases

//#region 🧪️Tests
//#endregion 🧪️Tests

//#region 🧪️FixtureTests
// 🧪️ Handcrafted mutation fixtures (contract D1, ticket 26/08/20/COMPOSE-TO-PUZZLE5D-MIGRATION),
// one case per mutation leaf. Wired HERE and not in `🦀️.rs`: that file is shared with the
// agents migrating the other stdio artifacts, so the production mounts there stay untouched while
// this artifact owns its own test mount. `#[path = "."]` re-bases the children on this file's own
// directory, which is what makes the leaf-relative path below resolve.
//#endregion 🧪️FixtureTests
