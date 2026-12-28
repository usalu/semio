//! 🖌️ Session of the puzzle 2d editor: the reserved import and clipboard jobs. See [`super`].

use crate::{editor::puzzle2d::snapshot::Puzzle2dInteractionSnapshot, editor::puzzle2d::snapshot::puzzle2d_clear_selection_write, editor::puzzle2d::recorder::puzzle2d_copy_fragment_from, editor::puzzle2d::recorder::puzzle2d_cut_operations_from, editor::puzzle2d::recorder::puzzle2d_paste_operations_on, editor::puzzle2d::snapshot::puzzle2d_selected_node_ids, editor::puzzle2d::snapshot::puzzle2d_selection_is_locked, editor::puzzle2d::snapshot::puzzle2d_selection_write};
use crate::editor::puzzle2d::config::Puzzle2dConfigMutation;
use crate::editor::puzzle2d::terminology::puzzle2d_labels;
use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{kernel::Effect, kernel::PastePlacement};
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::Media;
use semio_plugin::NoDraftMutation;
use semio_plugin::app::EphemeralEmit;
use semio_framework_pack_json::{json, Value};
use semio_framework_job::StepContext;
use semio_plugin::app::ArtifactToolCompletionRejection;
use semio_plugin::{ArtifactReservedToolJobRequest, ArtifactToolCompletion, MediaPayload};
use crate::editor::puzzle2d::{Puzzle2dPlayApp, interaction, snapshot};
use semio_plugin::component::ArtifactReservedToolInput;
use semio_framework_job::InteractiveJob;
use semio_plugin::component::ArtifactReservedJob;
use semio_framework_value::{DslValue, bounded_clone::DSL_VALUE_CLONE_MAXIMUM_DEPTH};
use semio_s_artifact_puzzle_2d_rewriting::{Puzzle2dRewrite, Puzzle2dTurn};
use semio_s_artifact_trinity_rewriting_inferences::{compile_rule, effective_bindings};
use semio_s_artifact_trinity_rewriting_inferences::rule_media::{REWRITE_MEDIA_MAX_BYTES, REWRITE_MEDIA_SCHEMA, REWRITE_MEDIA_TYPE, decode_invocation, decode_invocation_value};

//#region 🔖️PlayApp
//#region 🧵️ReservedJobs

/// 🔢️ Fixed per-collection descriptor budget for one `kit:in` fragment — an oversized collection is
/// refused outright rather than silently truncated.
const PUZZLE2D_IMPORT_SEMANTIC_ITEMS: usize = 64;
const PUZZLE2D_IMPORT_DECODED_ITEMS: usize = 4_096;
/// 🧬️ A relation revision can remove and reinsert its pair, alongside one catalog replacement.
const PUZZLE2D_IMPORT_MUTATION_ITEMS: usize = 2 * PUZZLE2D_IMPORT_SEMANTIC_ITEMS + 1;
pub const PUZZLE2D_IMPORT_TOOL_ID: &str = "import-media";
pub const PUZZLE2D_IMPORT_PORT: &str = "kit:in";
/// 🕸️ The port a `trinity.rewrite.invocation` rewrites the board through.
pub const PUZZLE2D_REWRITE_INPUT_PORT: &str = "rewrite:in";
/// ⏱️ Engine work units one rewrite turn may spend.
const PUZZLE2D_REWRITE_TURN_BUDGET: u32 = 256;
/// 🗂️ The exact root keys a `kit.catalog` fragment may carry — the shape
/// `Block2dPlayApp::export_media("catalog:out")` produces via
/// `crate::standards::v1::subsets::any::schema::inferences::puzzle2d_manifest_fragment`, which is puzzle2d's
/// own manifest vocabulary (`s/plugin/puzzle/app/2d/manifest/🔣️.json`), not block3d's.
const PUZZLE2D_IMPORT_ROOT_KEYS: &[&str] = &["schema", "id", "name", "axes", "blockCatalog", "portKinds", "wireKinds", "edgeKinds", "nodeKinds", "kindCompatibility"];
const PUZZLE2D_IMPORT_COLLECTIONS: &[&str] = &["portKinds", "wireKinds", "edgeKinds", "nodeKinds", "kindCompatibility"];

pub const PUZZLE2D_CATALOG_FILE_BYTES: usize = 256 * 1024;
pub(crate) const PUZZLE2D_CATALOG_PAYLOAD_BYTES: usize = PUZZLE2D_CATALOG_FILE_BYTES.div_ceil(3) * 4 + 128;

fn parse_puzzle2d_catalog_json(text: &str, file: bool) -> Result<Value, &'static str> {
    if text.len() > PUZZLE2D_CATALOG_FILE_BYTES {
        return Err("puzzle2d.catalog.capacity");
    }
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let fragment = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map_err(|_| "puzzle2d.catalog.invalid")?;
    let root = fragment.as_object().ok_or("puzzle2d.catalog.invalid")?;
    if root.iter().any(|(key, _)| !PUZZLE2D_IMPORT_ROOT_KEYS.contains(&key)) {
        return Err("puzzle2d.catalog.invalid");
    }
    match fragment.get("schema") {
        Some(schema) if schema.as_str() == Some("manifest") => {}
        None if !file => {}
        _ => return Err("puzzle2d.catalog.invalid"),
    }
    puzzle2d_block_catalog_id(&fragment)?;
    let mut has_rows = false;
    for key in PUZZLE2D_IMPORT_COLLECTIONS {
        if let Some(value) = fragment.get(*key) {
            let rows = value.as_array().ok_or("puzzle2d.catalog.invalid")?;
            if rows.len() > PUZZLE2D_IMPORT_SEMANTIC_ITEMS {
                return Err("puzzle2d.catalog.capacity");
            }
            has_rows |= !rows.is_empty();
        }
    }
    if file && !has_rows {
        return Err("puzzle2d.catalog.invalid");
    }
    Ok(fragment)
}

fn puzzle2d_block_catalog_id(fragment: &Value) -> Result<Option<&str>, &'static str> {
    let Some(marker) = fragment.get("blockCatalog") else { return Ok(None) };
    let id = fragment.get("id").and_then(Value::as_str).filter(|id| !id.trim().is_empty()).ok_or("puzzle2d.catalog.invalid")?;
    let nodes = fragment.get("nodeKinds").and_then(Value::as_array).ok_or("puzzle2d.catalog.invalid")?;
    let [node] = nodes.as_slice() else { return Err("puzzle2d.catalog.invalid") };
    if marker.as_bool() != Some(true) || node.get("id").and_then(Value::as_str) != Some(id)
        || ["portKinds", "kindCompatibility"].iter().any(|key| fragment.get(*key).and_then(Value::as_array).is_none())
    {
        return Err("puzzle2d.catalog.invalid");
    }
    Ok(Some(id))
}

fn puzzle2d_catalog_file(args: Option<&Value>) -> Result<Value, &'static str> {
    use semio_s_artifact_puzzle_2d_retained::editor::puzzle2d::commands::import_snapshot::{Puzzle2dOpenedFile, puzzle2d_opened_file};
    let args = args.ok_or("puzzle2d.catalog.invalid")?;
    let payload = args.get(semio_framework::kernel::IMPORT_ARGUMENT_PAYLOAD).and_then(Value::as_str).ok_or("puzzle2d.catalog.invalid")?;
    if payload.len() > PUZZLE2D_CATALOG_PAYLOAD_BYTES {
        return Err("puzzle2d.catalog.capacity");
    }
    if payload.starts_with("data:") {
        let Some(Puzzle2dOpenedFile::Json(content)) = puzzle2d_opened_file(args).map_err(|_| "puzzle2d.catalog.invalid")? else {
            return Err("puzzle2d.catalog.invalid");
        };
        parse_puzzle2d_catalog_json(&content, true)
    } else {
        parse_puzzle2d_catalog_json(payload, true)
    }
}

fn puzzle2d_job_fault(detail: &str) -> crate::puzzle_job::JobTurn {
    let bytes = detail.as_bytes();
    crate::puzzle_job::JobTurn::Fault(bytes[..bytes.len().min(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES)].to_vec())
}

fn puzzle2d_import_checkpoint(stage: u8, cursor: usize, decoded_items: usize, progress: u64) -> crate::puzzle_job::JobTurn {
    let mut state = [0u8; 25];
    state[0] = stage;
    state[1..9].copy_from_slice(&(cursor as u64).to_le_bytes());
    state[9..17].copy_from_slice(&(decoded_items as u64).to_le_bytes());
    state[17..25].copy_from_slice(&progress.to_le_bytes());
    crate::puzzle_job::JobTurn::Checkpoint { applied_progress: progress, state: state.to_vec() }
}

fn puzzle2d_import_text(row: &Value, key: &str) -> semio_framework_value::paged::PagedUtf8<{ usize::MAX }> {
    row.get(key).and_then(Value::as_str).unwrap_or_default().into()
}

fn puzzle2d_import_identity(row: &Value) -> Option<&str> {
    row.get("id").and_then(Value::as_str).filter(|id| !id.trim().is_empty())
}

fn puzzle2d_import_presentation<'a>(row: &'a Value, key: &str) -> Option<&'a Value> {
    row.get("presentation").and_then(|presentation| presentation.get(key))
}

fn puzzle2d_import_presentation_text(row: &Value, key: &str) -> semio_framework_value::paged::PagedUtf8<{ usize::MAX }> {
    puzzle2d_import_presentation(row, key).and_then(Value::as_str).unwrap_or_default().into()
}

/// 🏷️ Manifest rows carry `name` and no `label`; the catalog row wants both, so an absent label
/// mirrors the name rather than inventing a third spelling.
fn puzzle2d_import_label(row: &Value, name: &str) -> semio_framework_value::paged::PagedUtf8<{ usize::MAX }> {
    row.get("label").and_then(Value::as_str).filter(|label| !label.trim().is_empty()).unwrap_or(name).into()
}

fn puzzle2d_import_handle_template(node_kind_id: &str, index: usize, template: &Value) -> Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dHandleTemplate> {
    let handle_kind = template.get("handleKind").and_then(Value::as_str).filter(|kind| !kind.trim().is_empty())?;
    let name = template.get("name").and_then(Value::as_str).unwrap_or_default();
    Some(crate::standards::v1::subsets::any::schema::records::Puzzle2dHandleTemplate {
        id: puzzle2d_import_identity(template).map_or_else(|| format!("{node_kind_id}-h{index}"), str::to_string).into(),
        label: puzzle2d_import_label(template, name),
        name: name.into(),
        description: puzzle2d_import_text(template, "description"),
        icon: puzzle2d_import_text(template, "icon"),
        handle_kind: Some(handle_kind.into()),
        angle: template.get("angle").and_then(Value::as_f64).filter(|angle| angle.is_finite()).unwrap_or_default(),
        t: template.get("t").and_then(Value::as_f64).filter(|t| t.is_finite()),
        mandatory: template.get("mandatory").and_then(Value::as_bool),
        radius: template.get("radius").and_then(Value::as_f64).filter(|radius| radius.is_finite()),
    })
}

fn puzzle2d_manifest_member<T>(row: &Value, key: &str, parse: impl FnOnce(&Value) -> Option<T>) -> Option<Option<T>> {
    match row.get(key) {
        None | Some(Value::Null) => Some(None),
        Some(value) => parse(value).map(Some),
    }
}

fn puzzle2d_import_node_presentation(row: &Value) -> Option<Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dNodeKindPresentation>> {
    use crate::standards::v1::subsets::any::schema::records::{Puzzle2dNodeKindPresentation, puzzle2d_presentation_invariant};
    let Some(value) = row.get("presentation").filter(|value| !value.is_null()) else {
        return Some(None);
    };
    value.as_object()?;
    let text = |key| puzzle2d_manifest_member(value, key, |value| value.as_str().map(Into::into));
    let presentation = Puzzle2dNodeKindPresentation {
        shape: text("shape")?,
        radius: puzzle2d_manifest_member(value, "radius", Value::as_f64)?,
        width: puzzle2d_manifest_member(value, "width", Value::as_f64)?,
        height: puzzle2d_manifest_member(value, "height", Value::as_f64)?,
        color: text("color")?,
        icon_kind: text("iconKind")?,
    };
    puzzle2d_presentation_invariant(&presentation).ok()?;
    Some((presentation != Puzzle2dNodeKindPresentation::default()).then_some(presentation))
}

fn puzzle2d_import_catalog_rows<T: semio_framework_value::FromValue>(row: &Value, key: &str) -> Option<semio_framework_value_persistent::list::PagedList<T, { usize::MAX }>> {
    match row.get(key) {
        None | Some(Value::Null) => Some(Default::default()),
        Some(rows) => rows.as_array()?.iter().map(|row| T::from_value(semio_framework_value::ToValue::to_value(row)).ok()).collect(),
    }
}

fn puzzle2d_import_node_kind(row: &Value) -> Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogNodeKind> {
    let id = puzzle2d_import_identity(row)?;
    let name = row.get("name").and_then(Value::as_str).unwrap_or(id);
    let handles = match puzzle2d_import_presentation(row, "handles") {
        None | Some(Value::Null) => Default::default(),
        Some(templates) => templates.as_array()?.iter().enumerate().map(|(index, template)| puzzle2d_import_handle_template(id, index, template)).collect::<Option<_>>()?,
    };
    Some(crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogNodeKind {
        id: id.into(),
        label: puzzle2d_import_label(row, name),
        name: name.into(),
        description: puzzle2d_import_text(row, "description"),
        icon: match row.get("presentation").filter(|value| !value.is_null()) {
            Some(presentation) => puzzle2d_manifest_member(presentation, "icon", |value| value.as_str().map(Into::into))?,
            None => None,
        },
        image: puzzle2d_import_presentation_text(row, "image"),
        unit: puzzle2d_manifest_member(row, "unit", |value| value.as_str().map(Into::into))?,
        is_abstract: row.get("abstract").and_then(Value::as_bool).unwrap_or_default(),
        base_kinds: Default::default(),
        representations: Default::default(),
        handles,
        attributes: puzzle2d_import_catalog_rows(row, "attributes")?,
        authors: puzzle2d_import_catalog_rows(row, "authors")?,
        variant: puzzle2d_manifest_member(row, "variant", |value| value.as_str().map(Into::into))?,
        presentation: puzzle2d_import_node_presentation(row)?,
    })
}

#[cfg(test)]
#[test]
fn block_catalog_import_retains_authored_presentation_and_handle_identity() {
    let source = semio_framework_pack_json::json!({
        "id": "stair",
        "name": "Stair",
        "variant": "winter.α",
        "authors": [{"id":"author.α","name":"Zoë"},{"id":"author.β","name":"李","email":""}],
        "attributes": [{"id":"attribute-0","key":"finish","value":"dark"},{"id":"attribute-1","key":"finish","value":"gloss","definition":"finish.spec"}],
        "presentation": {
            "shape": "rectangle", "width": 73.875, "height": 42.375,
            "color": "#2758bc", "iconKind": "kit.α", "handles": [
                {"id": "east.α", "handleKind": "joint", "angle": -1.25, "radius": 31.0}
            ]
        }
    });
    let row = puzzle2d_import_node_kind(&source).expect("catalog kind");
    assert!(row.variant.as_ref().is_some_and(|variant| variant.eq_str("winter.α")));
    assert_eq!(row.attributes.iter().map(|attribute| attribute.value.to_string_owner()).collect::<Vec<_>>(), ["dark", "gloss"]);
    assert_eq!(row.authors.iter().map(|author| author.email.as_ref().map(|email| email.to_string_owner())).collect::<Vec<_>>(), [None, Some(String::new())]);
    let presentation = row.presentation.expect("catalog presentation");
    assert_eq!(presentation.width, Some(73.875));
    assert_eq!(presentation.height, Some(42.375));
    assert!(presentation.icon_kind.is_some_and(|icon| icon.eq_str("kit.α")));
    assert!(row.handles.iter().next().unwrap().id.eq_str("east.α"));
    let malformed = semio_framework_pack_json::json!({"id": "stair", "presentation": {"shape": "rectangle", "width": 0.0}});
    assert!(puzzle2d_import_node_kind(&malformed).is_none());
}

fn puzzle2d_import_handle_kind(row: &Value) -> Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogHandleKind> {
    let id = puzzle2d_import_identity(row)?;
    Some(crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogHandleKind {
        id: id.into(),
        code: None,
        label: puzzle2d_manifest_member(row, "label", |value| value.as_str().map(Into::into))?,
        name: puzzle2d_manifest_member(row, "name", |value| value.as_str().map(Into::into))?,
        order: None,
        compatible_with: Default::default(),
        description: puzzle2d_import_text(row, "description"),
        icon: puzzle2d_import_presentation_text(row, "icon"),
        color: puzzle2d_import_presentation_text(row, "color"),
        default_wire_kind: puzzle2d_import_presentation_text(row, "defaultWireKind"),
        catalog_id: puzzle2d_manifest_member(row, "catalogId", |value| value.as_str().filter(|id| !id.trim().is_empty()).map(Into::into))?,
    })
}

fn puzzle2d_import_edge_kind(row: &Value) -> Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogEdgeKind> {
    let id = puzzle2d_import_identity(row)?;
    let name = row.get("name").and_then(Value::as_str).unwrap_or(id);
    Some(crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogEdgeKind {
        id: id.into(),
        label: puzzle2d_import_label(row, name),
        name: name.into(),
        description: puzzle2d_import_text(row, "description"),
        icon: puzzle2d_import_presentation_text(row, "icon"),
        color: puzzle2d_import_presentation_text(row, "color"),
    })
}

fn puzzle2d_import_wire_kind(row: &Value) -> Option<crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogWireKind> {
    let id = puzzle2d_import_identity(row)?;
    let name = row.get("name").and_then(Value::as_str).unwrap_or(id);
    Some(crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogWireKind {
        id: id.into(),
        label: puzzle2d_import_label(row, name),
        name: name.into(),
        description: puzzle2d_import_text(row, "description"),
        icon: puzzle2d_import_presentation_text(row, "icon"),
        color: puzzle2d_import_presentation_text(row, "color"),
        default_edge_kind: puzzle2d_import_presentation_text(row, "defaultEdgeKind"),
    })
}

/// 🗂️ Id-keyed upsert — deterministic and order-independent, so a `multiplicity: Many` port that fans
/// in several catalog producers converges on the same bundle whatever order they arrive in. Reports
/// whether the bundle actually changed, so an idempotent re-delivery emits no operation at all.
fn puzzle2d_upsert_catalog_row<T: PartialEq>(rows: &mut semio_framework_value_persistent::list::PagedList<T, { usize::MAX }>, incoming: T, matches: impl Fn(&T) -> bool) -> bool {
    match rows.iter().position(matches) {
        Some(index) if rows[index] == incoming => false,
        Some(index) => {
            rows[index] = incoming;
            true
        }
        None => {
            rows.push(incoming);
            true
        }
    }
}

fn puzzle2d_rewrite_value_fits(value: &DslValue, depth: usize, remaining: &mut usize) -> Option<()> {
    if depth == 0 {
        return None;
    }
    *remaining = remaining.checked_sub(size_of::<DslValue>())?;
    match value {
        DslValue::String(text) => *remaining = remaining.checked_sub(text.len())?,
        DslValue::Bytes(_) => return None,
        DslValue::Array(items) => {
            for item in items {
                puzzle2d_rewrite_value_fits(item, depth - 1, remaining)?;
            }
        }
        DslValue::Object(fields) => {
            for (key, item) in fields.iter() {
                *remaining = remaining.checked_sub(size_of::<String>().saturating_add(key.len()))?;
                puzzle2d_rewrite_value_fits(item, depth - 1, remaining)?;
            }
        }
        DslValue::Null | DslValue::Bool(_) | DslValue::Number(_) => {}
    }
    Some(())
}

/// 📥️ Admits one bounded rule invocation and starts the rewrite of the board it arrived on.
fn puzzle2d_rewrite_import(snapshot: &crate::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot, media: &Media) -> Result<Puzzle2dRewrite, String> {
    let foreign = || "puzzle2d rewrite:in requires trinity.rewrite.invocation media".to_string();
    if media.media_type != REWRITE_MEDIA_TYPE {
        return Err(foreign());
    }
    let invocation = match &media.payload {
        MediaPayload::Structured { schema, json } if schema == REWRITE_MEDIA_SCHEMA => decode_invocation(json),
        MediaPayload::Intrinsic { schema, value } if schema == REWRITE_MEDIA_SCHEMA => {
            let mut remaining = REWRITE_MEDIA_MAX_BYTES;
            puzzle2d_rewrite_value_fits(value, DSL_VALUE_CLONE_MAXIMUM_DEPTH, &mut remaining).ok_or("puzzle2d rewrite:in payload exceeds its predecode cap")?;
            decode_invocation_value(value)
        }
        _ => return Err(foreign()),
    }
    .map_err(|error| format!("puzzle2d rewrite:in: {error}"))?;
    let rule = compile_rule(&invocation.rule).map_err(|diagnostics| format!("puzzle2d rewrite:in: rule: {diagnostics:?}"))?;
    let bindings = effective_bindings(&invocation.rule, &invocation.bindings);
    Puzzle2dRewrite::new(snapshot, rule, bindings).map_err(|refusal| format!("puzzle2d rewrite:in: {refusal}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle2dImportStage {
    Decode,
    HandleKinds,
    RemoveStaleHandleKinds,
    NodeKinds,
    EdgeKinds,
    WireKinds,
    Compatibility,
    RemoveStaleCompatibility,
    CatalogMutation,
    Complete,
    Rewrite,
}

/// 🎞️ The concrete resumable importer of `kit:in` and `rewrite:in`. For `kit:in` it normalizes one `kit.catalog` manifest fragment
/// (`portKinds`/`wireKinds`/`edgeKinds`/`nodeKinds`/`kindCompatibility`) into puzzle2d's own typed
/// `meta.kindCatalogs` vocabulary (`handles`/`wires`/`edges`/`nodes`) and its `meta.kindCompatibility`
/// table, one row per bounded step, and publishes the result as real undoable `Puzzle2dMutation`s —
/// never a direct state write. The producer this pairs with is `Block2dPlayApp`'s `"catalog:out"`
/// port, whose payload IS this exact 2d manifest shape (see
/// `🧱️block/🗿️artifacts/◻️2d/…/💡️inferences/🦀️.rs`'s `puzzle2d_manifest_fragment`).
pub struct Puzzle2dImportJob {
    pub fragment: Option<Value>,
    pub catalogs: crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCatalogs,
    compatibility: Vec<crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility>,
    catalog_owner: Option<semio_framework_value::paged::PagedUtf8<{ usize::MAX }>>,
    pub mutations: Vec<Puzzle2dMutation>,
    pub stage: Puzzle2dImportStage,
    pub cursor: usize,
    decoded_items: usize,
    compatibility_cursor: usize,
    handle_kind_cursor: usize,
    pub progress: u64,
    rewrite: Option<Puzzle2dRewrite>,
    catalog_changed: bool,
    pending_completion_rejection: Option<ArtifactToolCompletionRejection<EditorApp<Puzzle2dPlayApp>>>,
    completed: bool,
    outbox: crate::puzzle_job::JobOutbox,
    closing: bool,
    staged: bool,
    pub owners: crate::puzzle_job::WorkClosing<Puzzle2dImportOwners>,
}

/// ♻️ The owners one `Puzzle2dImportJob` still holds when it closes, retired as one controlled bundle.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Puzzle2dImportOwners {
    pub fragment: Option<Value>,
    pub catalogs: crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCatalogs,
    compatibility: Vec<crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility>,
    catalog_owner: Option<semio_framework_value::paged::PagedUtf8<{ usize::MAX }>>,
    pub mutations: Vec<Puzzle2dMutation>,
    pending_completion_rejection: Option<ArtifactToolCompletionRejection<EditorApp<Puzzle2dPlayApp>>>,
}

impl Default for Puzzle2dImportJob {
    fn default() -> Self {
        Self {
            fragment: None,
            catalogs: crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCatalogs::default(),
            compatibility: Vec::new(),
            catalog_owner: None,
            mutations: Vec::new(),
            stage: Puzzle2dImportStage::Decode,
            cursor: 0,
            decoded_items: 0,
            compatibility_cursor: 0,
            handle_kind_cursor: 0,
            progress: 0,
            rewrite: None,
            catalog_changed: false,
            pending_completion_rejection: None,
            completed: false,
            outbox: Default::default(),
            closing: false,
            staged: false,
            owners: Default::default(),
        }
    }

}

impl Puzzle2dImportJob {
    pub fn checkpoint(&self) -> crate::puzzle_job::JobTurn {
        puzzle2d_import_checkpoint(self.stage as u8, self.cursor, self.decoded_items, self.progress)
    }

    pub fn rows(&self, key: &str) -> &[Value] {
        self.fragment.as_ref().and_then(|fragment| fragment.get(key)).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
    }

    fn push_mutation(&mut self, mutation: Puzzle2dMutation) -> Result<(), &'static str> {
        if self.mutations.len() >= PUZZLE2D_IMPORT_MUTATION_ITEMS {
            return Err("puzzle2d kit:in mutation limit exceeded");
        }
        self.mutations.push(mutation);
        Ok(())
    }

    pub fn decode(&mut self,request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>)->Option<crate::puzzle_job::JobTurn>{
        let Some(ArtifactReservedToolInput::Media{port,media})=request.input.as_ref()else{return Some(puzzle2d_job_fault("puzzle2d import lost its original media owner"))};
        if port == PUZZLE2D_REWRITE_INPUT_PORT {
            return match puzzle2d_rewrite_import(&request.snapshot.typed, media) {
                Ok(rewrite) => {
                    self.rewrite = Some(rewrite);
                    None
                }
                Err(error) => Some(puzzle2d_job_fault(&error)),
            };
        }
        if port != PUZZLE2D_IMPORT_PORT {
            return Some(puzzle2d_job_fault("puzzle2d import requires kit:in or rewrite:in"));
        }
        let encoded;
        let media_json=match &media.payload{
            MediaPayload::Structured{json,..}=>json.as_str(),
            MediaPayload::Intrinsic{value,..}=>{encoded=semio_framework_pack_json::to_json_string(value);encoded.as_str()},
            MediaPayload::Binary{..}=>return Some(puzzle2d_job_fault("puzzle2d kit:in requires a structured payload")),
        };
        let fragment = match parse_puzzle2d_catalog_json(media_json, false) {
            Ok(fragment) => fragment,
            Err(code) => return Some(puzzle2d_job_fault(code)),
        };
        self.admit_catalog(&request.snapshot, fragment).err().map(puzzle2d_job_fault)
    }

    fn admit_catalog(&mut self, snapshot: &Puzzle2dPlaySnapshot, fragment: Value) -> Result<(), &'static str> {
        let meta = &snapshot.typed.meta;
        let existing_catalogs = meta.kind_catalogs.as_ref();
        let fragment_items = PUZZLE2D_IMPORT_COLLECTIONS.iter().try_fold(0usize, |total, key| total.checked_add(fragment.get(*key).and_then(Value::as_array).map_or(0, Vec::len)));
        let catalog_items = existing_catalogs.map_or(0, |catalogs| {
            catalogs.nodes.len().saturating_add(catalogs.handles.len()).saturating_add(catalogs.edges.len()).saturating_add(catalogs.wires.len())
        });
        self.decoded_items = match fragment_items.and_then(|items| items.checked_add(catalog_items)).and_then(|items| items.checked_add(meta.kind_compatibility.len())) {
            Some(items) if items <= PUZZLE2D_IMPORT_DECODED_ITEMS => items,
            _ => return Err("puzzle2d.catalog.capacity"),
        };
        self.catalog_owner = puzzle2d_block_catalog_id(&fragment)?.map(Into::into);
        self.catalogs = existing_catalogs.cloned().unwrap_or_default();
        self.compatibility.extend(meta.kind_compatibility.iter().cloned());
        self.catalog_changed = existing_catalogs.is_none() && PUZZLE2D_IMPORT_COLLECTIONS.iter().any(|key| fragment.get(*key).and_then(Value::as_array).is_some_and(|rows| !rows.is_empty()));
        self.fragment = Some(fragment);
        self.stage = Puzzle2dImportStage::HandleKinds;
        Ok(())
    }
}

impl Puzzle2dImportJob {
    pub fn turn(&mut self, request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>, cx: &mut StepContext<'_>) -> crate::puzzle_job::JobTurn {
        if self.closing || cx.is_cancelled() {
            return crate::puzzle_job::JobTurn::Cancelled;
        }
        if self.pending_completion_rejection.is_some() {
            return puzzle2d_job_fault("puzzle2d import completion remains rejected");
        }
        if self.stage == Puzzle2dImportStage::Decode {
            cx.set_stage("puzzle2d-import-decode");
            if let Some(outcome) = self.decode(request) {
                return outcome;
            }
            if self.rewrite.is_some() {
                self.stage = Puzzle2dImportStage::Rewrite;
            }
            self.progress = self.progress.saturating_add(1);
            cx.consume_fuel(1);
            return self.checkpoint();
        }
        if self.stage == Puzzle2dImportStage::Complete {
            cx.set_stage("puzzle2d-import-publish");
            if !self.completed {
                let completion = &request.completion;
                if !completion.has_mounted_consumer() {
                    return puzzle2d_job_fault("puzzle2d import completion consumer is absent");
                }
                if let Err(rejected) = completion.complete(Ok(self.catalog_emit()), EphemeralEmit::default()) {
                    let message = rejected.fault.message.clone();
                    self.pending_completion_rejection = Some(rejected);
                    return puzzle2d_job_fault(&message);
                }
                self.completed = true;
            }
            return crate::puzzle_job::JobTurn::Complete;
        }
        self.plan_turn(cx)
    }

    fn catalog_emit(&mut self) -> Emit<Puzzle2dMutation, Puzzle2dConfigMutation, NoDraftMutation> {
        let artifact_mutations = std::mem::take(&mut self.mutations);
        let ui_scope = if artifact_mutations.is_empty() { UiDirtyScope::None } else { UiDirtyScope::Full };
        Emit { artifact_mutations, ui_scope, ..Default::default() }
    }

    fn next_owned_handle_kind(&self) -> Option<usize> {
        let owner = self.catalog_owner.as_ref()?;
        self.catalogs.handles.iter().enumerate().skip(self.handle_kind_cursor)
            .find_map(|(index, row)| (row.catalog_id.as_ref() == Some(owner)).then_some(index))
    }

    fn remove_stale_handle_kind(&mut self) -> bool {
        let Some(index) = self.next_owned_handle_kind() else { return false };
        self.catalogs.handles.remove(index);
        self.catalog_changed = true;
        true
    }

    fn plan_handle_kind(&mut self, mut incoming: crate::standards::v1::subsets::any::schema::records::Puzzle2dCatalogHandleKind) -> Result<(), &'static str> {
        let Some(owner) = self.catalog_owner.as_ref() else {
            if incoming.catalog_id.is_some() {
                return Err("puzzle2d.catalog.invalid");
            }
            let id = incoming.id.clone();
            self.catalog_changed |= puzzle2d_upsert_catalog_row(&mut self.catalogs.handles, incoming, |row| row.catalog_id.is_none() && row.id == id);
            return Ok(());
        };
        if incoming.catalog_id.as_ref().is_some_and(|id| id != owner) {
            return Err("puzzle2d.catalog.invalid");
        }
        incoming.catalog_id = Some(owner.clone());
        let next = self.next_owned_handle_kind().unwrap_or(self.catalogs.handles.len());
        let existing = self.catalogs.handles.iter().position(|row| row.catalog_id.as_ref() == Some(owner) && row.id == incoming.id);
        self.handle_kind_cursor = next + 1;
        if let Some(index) = existing {
            if index < next {
                return Err("puzzle2d.catalog.duplicate-handle-kind-id");
            }
            if index == next {
                if self.catalogs.handles[index] != incoming {
                    self.catalogs.handles[index] = incoming;
                    self.catalog_changed = true;
                }
                return Ok(());
            }
            self.catalogs.handles.remove(index);
        }
        self.catalogs.handles.insert(next, incoming);
        self.catalog_changed = true;
        Ok(())
    }

    fn next_owned_compatibility(&self) -> Option<usize> {
        let owner = self.catalog_owner.as_ref()?;
        self.compatibility[self.compatibility_cursor..].iter().position(|row| row.catalog_id.as_ref() == Some(owner))
            .map(|index| self.compatibility_cursor + index)
    }

    fn remove_compatibility(&mut self, index: usize) -> Result<(), &'static str> {
        let row = &self.compatibility[index];
        let mutation = crate::standards::v1::subsets::any::schema::mutations::disconnect_kind_compatibility(row);
        self.push_mutation(mutation)?;
        self.compatibility.remove(index);
        Ok(())
    }

    fn insert_compatibility(&mut self, row: crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility, index: usize) -> Result<(), &'static str> {
        let mutation = crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility(row.clone(), Some(index));
        self.push_mutation(mutation)?;
        self.compatibility.insert(index, row);
        Ok(())
    }

    fn plan_compatibility(&mut self, mut row: crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility) -> Result<(), &'static str> {
        if let Some(owner) = self.catalog_owner.as_ref() {
            if row.id.as_ref().is_none_or(|id| id.is_empty())
                || row.catalog_id.as_ref().is_some_and(|id| id != owner)
            {
                return Err("puzzle2d.catalog.invalid");
            }
            row.catalog_id = Some(owner.clone());
            let next = self.next_owned_compatibility().unwrap_or(self.compatibility.len());
            let existing = self.compatibility.iter().position(|old| old.identity() == row.identity());
            if let Some(index) = existing {
                if index < self.compatibility_cursor {
                    return Err("puzzle2d.catalog.duplicate-rule-id");
                }
                if index == next && self.compatibility[index] == row {
                    self.compatibility_cursor = next + 1;
                    return Ok(());
                }
                self.remove_compatibility(index)?;
            }
            self.insert_compatibility(row, next)?;
            self.compatibility_cursor = next + 1;
            return Ok(());
        }

        if row.catalog_id.is_some() {
            return Err("puzzle2d.catalog.invalid");
        }
        let existing = self.compatibility.iter().position(|old| old.identity() == row.identity());
        if let Some(index) = existing {
            if self.compatibility[index] == row {
                return Ok(());
            }
            self.remove_compatibility(index)?;
        }
        self.insert_compatibility(row, existing.unwrap_or(self.compatibility.len()))
    }

    fn plan_turn(&mut self, cx: &mut StepContext<'_>) -> crate::puzzle_job::JobTurn {
        match self.stage {
            Puzzle2dImportStage::Decode => return puzzle2d_job_fault("puzzle2d.catalog.invalid"),
            Puzzle2dImportStage::Rewrite => {
                cx.set_stage("puzzle2d-rewrite");
                let Some(rewrite) = self.rewrite.as_mut() else {
                    return puzzle2d_job_fault("puzzle2d rewrite:in lost its rewrite run");
                };
                match rewrite.advance(PUZZLE2D_REWRITE_TURN_BUDGET) {
                    Ok(Puzzle2dTurn::Running { changes, .. }) => self.cursor = changes,
                    Ok(Puzzle2dTurn::Done(mutations)) => {
                        self.mutations = mutations;
                        self.rewrite = None;
                        self.stage = Puzzle2dImportStage::Complete;
                    }
                    Err(refusal) => return puzzle2d_job_fault(&format!("puzzle2d rewrite:in: {refusal}")),
                }
            }
            Puzzle2dImportStage::HandleKinds => {
                cx.set_stage("puzzle2d-import-handle-kind");
                let admitted = self.rows("portKinds").get(self.cursor).map(puzzle2d_import_handle_kind);
                match admitted {
                    Some(None) => return puzzle2d_job_fault("puzzle2d kit:in port kind is missing its identity"),
                    Some(Some(kind)) => {
                        if let Err(error) = self.plan_handle_kind(kind) {
                            return puzzle2d_job_fault(error);
                        }
                        self.cursor += 1;
                    }
                    None => {
                        self.stage = Puzzle2dImportStage::RemoveStaleHandleKinds;
                        self.cursor = 0;
                    }
                }
            }
            Puzzle2dImportStage::RemoveStaleHandleKinds => {
                cx.set_stage("puzzle2d-import-remove-stale-handle-kinds");
                if !self.remove_stale_handle_kind() {
                    self.stage = Puzzle2dImportStage::NodeKinds;
                }
            }
            Puzzle2dImportStage::NodeKinds => {
                cx.set_stage("puzzle2d-import-node-kind");
                let admitted = self.rows("nodeKinds").get(self.cursor).map(puzzle2d_import_node_kind);
                match admitted {
                    Some(None) => return puzzle2d_job_fault("puzzle2d kit:in node kind is missing its identity"),
                    Some(Some(kind)) => {
                        let id = kind.id.clone();
                        let changed = puzzle2d_upsert_catalog_row(&mut self.catalogs.nodes, kind, |row| row.id == id);
                        self.catalog_changed |= changed;
                        self.cursor += 1;
                    }
                    None => {
                        self.stage = Puzzle2dImportStage::EdgeKinds;
                        self.cursor = 0;
                    }
                }
            }
            Puzzle2dImportStage::EdgeKinds => {
                cx.set_stage("puzzle2d-import-edge-kind");
                let admitted = self.rows("edgeKinds").get(self.cursor).map(puzzle2d_import_edge_kind);
                match admitted {
                    Some(None) => return puzzle2d_job_fault("puzzle2d kit:in edge kind is missing its identity"),
                    Some(Some(kind)) => {
                        let id = kind.id.clone();
                        let changed = puzzle2d_upsert_catalog_row(&mut self.catalogs.edges, kind, |row| row.id == id);
                        self.catalog_changed |= changed;
                        self.cursor += 1;
                    }
                    None => {
                        self.stage = Puzzle2dImportStage::WireKinds;
                        self.cursor = 0;
                    }
                }
            }
            Puzzle2dImportStage::WireKinds => {
                cx.set_stage("puzzle2d-import-wire-kind");
                let admitted = self.rows("wireKinds").get(self.cursor).map(puzzle2d_import_wire_kind);
                match admitted {
                    Some(None) => return puzzle2d_job_fault("puzzle2d kit:in wire kind is missing its identity"),
                    Some(Some(kind)) => {
                        let id = kind.id.clone();
                        let changed = puzzle2d_upsert_catalog_row(&mut self.catalogs.wires, kind, |row| row.id == id);
                        self.catalog_changed |= changed;
                        self.cursor += 1;
                    }
                    None => {
                        self.stage = Puzzle2dImportStage::Compatibility;
                        self.cursor = 0;
                    }
                }
            }
            Puzzle2dImportStage::Compatibility => {
                cx.set_stage("puzzle2d-import-kind-relation");
                let Some(row) = self.rows("kindCompatibility").get(self.cursor).cloned() else {
                    self.stage = Puzzle2dImportStage::RemoveStaleCompatibility;
                    self.cursor = 0;
                    self.progress = self.progress.saturating_add(1);
                    cx.consume_fuel(1);
                    return self.checkpoint();
                };
                let Ok(parsed) = <crate::standards::v1::subsets::any::schema::records::Puzzle2dKindCompatibility as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&row)) else {
                    return puzzle2d_job_fault("puzzle2d kit:in kind relation is malformed");
                };
                if let Err(error) = self.plan_compatibility(parsed) {
                    return puzzle2d_job_fault(error);
                }
                self.cursor += 1;
            }
            Puzzle2dImportStage::RemoveStaleCompatibility => {
                cx.set_stage("puzzle2d-import-remove-stale-rules");
                if let Some(index) = self.next_owned_compatibility() {
                    if let Err(error) = self.remove_compatibility(index) {
                        return puzzle2d_job_fault(error);
                    }
                } else {
                    self.stage = Puzzle2dImportStage::CatalogMutation;
                }
            }
            Puzzle2dImportStage::CatalogMutation => {
                cx.set_stage("puzzle2d-import-kind-catalogs");
                if self.catalog_changed {
                    let mutation = crate::standards::v1::subsets::any::schema::mutations::replace_kind_catalogs(Some(std::mem::take(&mut self.catalogs)));
                    if let Err(error) = self.push_mutation(mutation) {
                        return puzzle2d_job_fault(error);
                    }
                    self.catalog_changed = false;
                }
                self.stage = Puzzle2dImportStage::Complete;
            }
            Puzzle2dImportStage::Complete => return crate::puzzle_job::JobTurn::Complete,
        }
        self.progress = self.progress.saturating_add(1);
        cx.consume_fuel(1);
        self.checkpoint()
    }
}

impl Puzzle2dImportJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>, cx: &mut StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        match self.outbox.phase(cx)? {
            crate::puzzle_job::OutboxPhase::Building => return self.outbox.advance(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
            crate::puzzle_job::OutboxPhase::Delivered | crate::puzzle_job::OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            crate::puzzle_job::OutboxPhase::Idle => {}
        }
        let turn = if cx.fuel_exhausted() || cx.deadline_exceeded() { crate::puzzle_job::JobTurn::Yield } else { self.turn(request,cx) };
        self.outbox.settle(turn, cx).map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<Puzzle2dPlayApp>> for Puzzle2dImportJob {
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>,cx:&mut StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(request,cx))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        self.outbox.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self){self.closing=true;}
    fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if !self.staged{return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Puzzle2dImportOwners>()+std::mem::size_of::<Option<Puzzle2dImportOwners>>()+std::mem::size_of::<bool>(),depth:1,..Default::default()})}
        crate::puzzle_job::job_close_demands(&self.outbox,&self.owners,body)
    }
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        self.closing=true;
        if !self.staged{
            let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_retained_step(cx,demand,|_|{
                self.owners.stage(Puzzle2dImportOwners{fragment:self.fragment.take(),catalogs:std::mem::take(&mut self.catalogs),compatibility:std::mem::take(&mut self.compatibility),catalog_owner:self.catalog_owner.take(),mutations:std::mem::take(&mut self.mutations),pending_completion_rejection:self.pending_completion_rejection.take()});self.staged=true;
                semio_framework_value::RetainedWorkOutcome::<semio_framework_value::RetainedCloneStep,semio_framework_value::ValueError>{result:Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
            })
        }
        semio_framework_job::close_original_nested_step(cx,|cx,_|crate::puzzle_job::job_close_step(&mut self.outbox,&mut self.owners,cx))
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.staged && self.outbox.terminal_is_empty() && self.owners.is_empty()
    }
}


type CatalogEditor = EditorApp<Puzzle2dPlayApp>;

pub(crate) const PUZZLE2D_CATALOG_IMPORT_ACTION: &str = "importCatalog";
pub(crate) const PUZZLE2D_CATALOG_PICKER_ACTION: &str = "openImportCatalog";

fn puzzle2d_catalog_fault(code: &'static str, detail: &str) -> semio_framework_job::OriginalTurnFailure {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), detail.to_owned()).into()
}

pub(crate) struct Puzzle2dOpenCatalogWork;

impl semio_plugin::retained_command::ArtifactCommandWork<CatalogEditor> for Puzzle2dOpenCatalogWork {
    fn tool_id(&self) -> &'static str { PUZZLE2D_CATALOG_PICKER_ACTION }

    fn extent(&self, command: &snapshot::Puzzle2dCommand, _: &Puzzle2dPlaySnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<CatalogEditor>>) -> Option<usize> {
        (command.action_id() == self.tool_id()).then_some(1)
    }

    fn step(&mut self, _: &semio_plugin::retained_command::ArtifactCommandInputs<'_, CatalogEditor>, _: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<CatalogEditor>, semio_framework_job::OriginalTurnFailure> {
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(PUZZLE2D_CATALOG_FILE_BYTES as u32),
            req: semio_plugin::RequestId(123),
            accept: "application/json,.json".into(),
            read_as: Some("dataUrl".into()),
            import_action: PUZZLE2D_CATALOG_IMPORT_ACTION.into(),
            multiple: false,
            args: None,
        })))
    }
}

/// 📂️ Applies a catalog picked from disk using the same staged merge as the live media input.
#[derive(Default)]
pub(crate) struct Puzzle2dCatalogFileWork {
    import: Puzzle2dImportJob,
}

impl semio_plugin::retained_command::ArtifactCommandWork<CatalogEditor> for Puzzle2dCatalogFileWork {
    fn tool_id(&self) -> &'static str { PUZZLE2D_CATALOG_IMPORT_ACTION }
    fn publishes_checkpoints(&self) -> bool { false }

    fn extent(&self, command: &snapshot::Puzzle2dCommand, _: &Puzzle2dPlaySnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<CatalogEditor>>) -> Option<usize> {
        let capacity = semio_plugin::retained_command::ArtifactRetainedWorkCapacity::for_invertible_items(PUZZLE2D_IMPORT_MUTATION_ITEMS);
        (command.action_id() == self.tool_id()).then_some(capacity.work_items())
    }

    fn work_demands(&self, _: &semio_plugin::retained_command::ArtifactCommandInputs<'_, CatalogEditor>, _: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        crate::retained_command::step_demands::<CatalogEditor>(std::mem::size_of::<Self>())
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, CatalogEditor>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<CatalogEditor>, semio_framework_job::OriginalTurnFailure> {
        use crate::puzzle_job::JobTurn;
        use semio_plugin::retained_command::ArtifactCommandWorkStep;
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "puzzle2d-catalog-import", preview: b"" });
        }
        if self.import.stage == Puzzle2dImportStage::Decode {
            let code = |code| puzzle2d_catalog_fault(code, code);
            let fragment = puzzle2d_catalog_file(input.command.args()).map_err(code)?;
            self.import.admit_catalog(input.snapshot, fragment).map_err(code)?;
            cx.consume_fuel(1);
            return Ok(ArtifactCommandWorkStep::Progress { stage: "puzzle2d-catalog-read", preview: br#"{"en":"Reading the catalog","de":"Katalog wird gelesen"}"# });
        }
        match self.import.plan_turn(cx) {
            JobTurn::Complete => Ok(ArtifactCommandWorkStep::Complete(self.import.catalog_emit())),
            JobTurn::Fault(detail) => Err(puzzle2d_catalog_fault("puzzle2d.catalog.invalid", &String::from_utf8_lossy(&detail))),
            _ => Ok(ArtifactCommandWorkStep::Progress { stage: "puzzle2d-catalog-merge", preview: r#"{"en":"Merging catalog kinds","de":"Katalogarten werden zusammengeführt"}"#.as_bytes() }),
        }
    }

    fn begin_close(&mut self) {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        self.import.begin_close();
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        self.import.close_step(cx)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        Ok(self.import.close_demands(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        Ok(self.import.close_demands(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        Ok(self.import.close_demands(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        Ok(self.import.close_demands(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        use semio_plugin::plugin_app_close_prelude::ArtifactReservedWork;
        self.import.terminal_is_empty()
    }
}

/// 📋️ One-step reserved copy/cut/paste job — the framework route is an empty stub unless the app owns
/// this producer, so puzzle2d owning it is what makes `mod+c`/`mod+x`/`mod+v` and the context-menu
/// clipboard rows do anything at all. Every arm answers in one step: a cut is copy-plus-delete as ONE
/// artifact edit, and a paste is one insert whose clones the app re-selects.
pub struct Puzzle2dClipboardJob{
    rejection:Option<ArtifactToolCompletionRejection<EditorApp<Puzzle2dPlayApp>>>,
    fault:Option<Vec<u8>>,
    outbox:crate::puzzle_job::JobOutbox,
    closing:bool,
    staged:bool,
    completed:bool,
    owners:crate::puzzle_job::WorkClosing<Puzzle2dClipboardOwners>,
    construction:semio_plugin::MediaConstruction,
}
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Puzzle2dClipboardOwners{rejection:Option<ArtifactToolCompletionRejection<EditorApp<Puzzle2dPlayApp>>>,fault:Option<Vec<u8>>}
impl Default for Puzzle2dClipboardJob{
    fn default()->Self{Self{rejection:None,fault:None,outbox:Default::default(),closing:false,staged:false,completed:false,owners:Default::default(),construction:Default::default()}}
}
impl Puzzle2dClipboardJob{
    pub fn emit(request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>) -> Result<Emit<Puzzle2dMutation, Puzzle2dConfigMutation, NoDraftMutation>, Fault> {
        let Some(ArtifactReservedToolInput::Action{args,interaction})=request.input.as_ref()else{return Ok(Emit::default())};
        let args=args.as_ref();let owned=request.snapshot.as_ref();let snapshot=owned.value();let state=interaction.get();
        let selected=|| match state.selection.get(crate::editor::puzzle2d::snapshot::PUZZLE2D_INTERACTION_DOMAIN).filter(|selection|!selection.ids.is_empty()){
            Some(selection)=>puzzle2d_selected_node_ids(snapshot,&selection.ids),
            None=>puzzle2d_selected_node_ids(snapshot,state.selection.values().flat_map(|selection|selection.ids.iter())),
        };
        Ok(match request.tool_id.as_str() {
            "copy" => match puzzle2d_copy_fragment_from(snapshot, &selected()) {
                Ok(fragment) => Emit { effects: vec![Effect::ClipboardWrite { fragment }], ui_scope: UiDirtyScope::None, ..Default::default() },
                Err(_) => Emit::default(),
            },
            "cut" => {
                let selected = selected();
                let Ok(fragment) = puzzle2d_copy_fragment_from(snapshot, &selected) else { return Ok(Emit::default()) };
                if puzzle2d_selection_is_locked(snapshot, &selected) {
                    let labels=request.ui_axes.map(|(locale,terminology)|crate::editor::puzzle2d::terminology::puzzle2d_labels_for_axes(locale,terminology)).ok_or_else(||Fault::from("puzzle2d clipboard notification requires the caller's explicit presentation axes"))?;
                    return Ok(Emit { effects: vec![Effect::Notify { message: labels.cut_locked.as_str().to_string() }], ui_scope: UiDirtyScope::None, ..Default::default() });
                }
                let mutations = puzzle2d_cut_operations_from(owned, &selected);
                let clear = puzzle2d_clear_selection_write(snapshot, &selected).into_iter().collect();
                Emit { artifact_mutations: mutations, effects: vec![Effect::ClipboardWrite { fragment }], interaction_writes: clear, ..Default::default() }
            }
            "paste" => {
                let Some(args) = args else { return Ok(Emit::default()) };
                let Ok(placement) = PastePlacement::from_action_args(args) else { return Ok(Emit::default()) };
                let Some(fragment) = args.get("fragment").and_then(|value| semio_framework_value::FromValue::from_value(value.clone()).ok()) else {
                    return Ok(Emit::default());
                };
                match puzzle2d_paste_operations_on(owned, &fragment, &placement) {
                    Ok((mutations, pasted)) => Emit { artifact_mutations: mutations, interaction_writes: vec![puzzle2d_selection_write(snapshot, &pasted)], ..Default::default() },
                    Err(_) => Emit::default(),
                }
            }
            _ => Emit::default(),
        })
    }
    fn turn(&mut self,request:&mut ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>,cx:&mut StepContext<'_>)->Result<crate::puzzle_job::JobTurn,semio_framework_job::OriginalTurnFailure>{
        use crate::puzzle_job::JobTurn;
        use semio_framework_value::{RetainedCloneProgress,RetirementDemand};
        if self.closing||cx.is_cancelled(){return Ok(JobTurn::Cancelled)}
        if cx.should_yield(){return Ok(JobTurn::Yield)}
        if self.fault.is_some(){
            let bytes=2*std::mem::size_of::<Vec<u8>>();if !cx.retained_work_can_enter(RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}){return Ok(JobTurn::Yield)}
            let source=self.fault.take().unwrap();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(JobTurn::Fault(source))
        }
        if self.rejection.is_some(){
            let text=b"puzzle2d-clipboard-completion-rejected";
            let bytes=text.len()+2*std::mem::size_of::<Vec<u8>>();
            self.construction.built(cx,&mut self.fault,semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes:bytes,capacity_bytes:text.len(),release_bytes:0,depth:1},||{
                let source=text.to_vec();let capacity=source.capacity();Ok((source,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,retained_capacity_bytes:capacity,..Default::default()}))
            })?;
            return Ok(JobTurn::Yield)
        }
        if !request.raw_wire.is_empty(){
            let bytes=2*std::mem::size_of::<Vec<u8>>();if !cx.retained_work_can_enter(RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}){return Ok(JobTurn::Yield)}
            let source=std::mem::take(&mut request.raw_wire);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);return Ok(JobTurn::Prepare(source))
        }
        if self.completed{return Ok(JobTurn::Complete)}
        let emit=Self::emit(request);cx.consume_fuel(1);
        if let Err(rejected)=request.completion.complete(emit,EphemeralEmit::default()){self.rejection=Some(rejected);return Ok(JobTurn::Yield)}
        self.completed=true;Ok(JobTurn::Complete)
    }
    fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>,cx:&mut StepContext<'_>)->Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>{
        match self.outbox.phase(cx)?{
            crate::puzzle_job::OutboxPhase::Building=>return self.outbox.advance(cx).map_err(Into::into),
            crate::puzzle_job::OutboxPhase::Delivered|crate::puzzle_job::OutboxPhase::Retiring=>{self.outbox.retire_step(cx)?;return Ok(None)}
            crate::puzzle_job::OutboxPhase::Idle=>{}
        }
        let turn=self.turn(request,cx)?;self.outbox.settle(turn,cx).map_err(Into::into)
    }
}
impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<Puzzle2dPlayApp>> for Puzzle2dClipboardJob{
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<Puzzle2dPlayApp>>,cx:&mut StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(request,cx))}
    fn borrow_outcome<'a>(&'a self,descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,semio_framework_value::ValueError>{self.outbox.borrow_outcome(descriptor)}
    fn begin_close(&mut self){self.closing=true;}
    fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if !self.construction.terminal_is_empty(){return self.construction.close_demand(body)}
        if !self.staged{return Ok(semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Puzzle2dClipboardOwners>()+std::mem::size_of::<Option<Puzzle2dClipboardOwners>>()+std::mem::size_of::<bool>(),depth:1,..Default::default()})}
        crate::puzzle_job::job_close_demands(&self.outbox,&self.owners,body)
    }
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        self.closing=true;
        if !self.construction.terminal_is_empty(){if let Some(progress)=self.construction.close_step(cx)?{return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress})}}
        if !self.staged{
            let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_retained_step(cx,demand,|_|{
                self.owners.stage(Puzzle2dClipboardOwners{rejection:self.rejection.take(),fault:self.fault.take()});self.staged=true;
                semio_framework_value::RetainedWorkOutcome::<semio_framework_value::RetainedCloneStep,semio_framework_value::ValueError>{result:Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
            })
        }
        semio_framework_job::close_original_nested_step(cx,|cx,_|crate::puzzle_job::job_close_step(&mut self.outbox,&mut self.owners,cx))
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.staged&&self.outbox.terminal_is_empty()&&self.owners.is_empty()&&self.construction.terminal_is_empty()}
}
//#endregion 🧵️ReservedJobs
//#endregion 🔖️PlayApp
