//! 📥️ Import job of the puzzle 5d editor session: the reserved snapshot import job with its fixed-page state machine. See [`super`].
pub use semio_s_artifact_puzzle_5d_geometry_import::geometry;

use semio_framework_job::InteractiveJob;
use semio_plugin::ArtifactReservedJob;

use crate::standards::v1::subsets::any::schema::play_snapshot::Puzzle5dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle5dMutation;
use crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs;
use semio_plugin::ArtifactReservedToolJobRequest;
use semio_plugin::ArtifactToolCompletion;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::EphemeralEmit;
use semio_plugin::Media;
use semio_framework_value::FromValue;
use semio_framework_pack_json::{parse, Value};
use crate::editor::puzzle5d::session::support::{puzzle5d_import_checkpoint, puzzle5d_job_fault, puzzle5d_step_envelope};
use crate::editor::puzzle5d::Puzzle5dPlayApp;
use crate::editor::puzzle5d::entities::{PUZZLE5D_IMPORT_DECODED_ITEMS, PUZZLE5D_IMPORT_MEDIA_BYTES, PUZZLE5D_IMPORT_MUTATIONS_PER_PAGE, PUZZLE5D_IMPORT_MUTATION_ITEMS, PUZZLE5D_IMPORT_MUTATION_PAGES, PUZZLE5D_IMPORT_SEMANTIC_ITEMS, PUZZLE5D_RESERVED_PAGE_BYTES, puzzle5d_editor_projection};
use semio_s_artifact_puzzle_5d_rewriting::{Puzzle5dRewrite, Puzzle5dTurn, start_puzzle5d_rewrite};
use semio_framework_job::{InteractiveJobCloseStep, StepContext};
use semio_framework_value::{DslValue, bounded_clone::DSL_VALUE_CLONE_MAXIMUM_DEPTH};
use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
use semio_s_artifact_trinity_rewriting_inferences::rule_media::{
    REWRITE_MEDIA_MAX_BYTES, REWRITE_MEDIA_SCHEMA, REWRITE_MEDIA_TYPE, decode_invocation, decode_invocation_value,
};

type Puzzle5dCompatibility = crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCompatibility;
type Puzzle5dCompatibilityRead = store::os_store::snapshot_read::SnapshotRead<Puzzle5dPlaySnapshot>;
type Puzzle5dCompatibilityClone = store::os_store::snapshot_read::SnapshotReadFieldClone<Puzzle5dPlaySnapshot, Puzzle5dCompatibility>;

fn puzzle5d_compatibility_at(snapshot: &Puzzle5dPlaySnapshot, index: usize) -> Option<&Puzzle5dCompatibility> {
    snapshot.typed().kind_compatibility.get(index)
}

pub const PUZZLE5D_REWRITE_INPUT_PORT: &str = "rewrite:in";
const MAX_REWRITE_GRAPH_ITEMS: usize = 16_384;
const REWRITE_TURN_BUDGET: u32 = 256;

//#region 🧵️ReservedJobs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle5dImportStage {
    Envelope,
    Decode,
    CensusParts,
    ReserveCatalogParts,
    ReserveCatalogGrips,
    ReserveCatalogFasteners,
    ReserveCatalogRopes,
    ReserveCompatibility,
    ReservePartIndex,
    ReserveGripIndex,
    ReserveCompatibilityIndex,
    ReserveMutations,
    LoadCatalogParts,
    LoadCatalogGrips,
    LoadCatalogFasteners,
    LoadCatalogRopes,
    LoadCompatibility,
    IndexParts,
    IndexGrips,
    IndexCompatibility,
    Parts,
    PartReserve,
    PartVortices,
    BlockRepresentations,
    PartPublish,
    Grips,
    BlockFastener,
    BlockGripPublish,
    Compatibility,
    CatalogMutation,
    Complete,
    RewritePlan,
    GeometryBase,
    GeometryMerge,
}

/// ♻️ The owners one `Puzzle5dImportJob` still holds when it closes, retired as one controlled bundle.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Puzzle5dImportOwners {
    input:Option<semio_plugin::ArtifactReservedToolInput>,
    media_json: Option<String>,
    geometry_import: geometry::GeometryCatalogImport,
    pub fragment: Option<Value>,
    pub catalogs: crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs,
    pub compatibility: Vec<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCompatibility>,
    compatibility_read: Option<Puzzle5dCompatibilityRead>,
    compatibility_pending: Option<Puzzle5dCompatibility>,
    part_index: Vec<(String, usize)>,
    grip_index: Vec<(String, usize)>,
    compatibility_index: Vec<((String, String), usize)>,
    mutation_pages: [Vec<Puzzle5dMutation>; PUZZLE5D_IMPORT_MUTATION_PAGES],
    rewrite_mutations: Option<Vec<Puzzle5dMutation>>,
    current_part: Option<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind>,
    pub pending_completion_rejection: Option<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<Puzzle5dPlayApp>>>,
}

pub struct Puzzle5dImportJob {
    pub raw_cursor: usize,
    pub raw_page: [u8; PUZZLE5D_RESERVED_PAGE_BYTES],
    pub raw_page_len: usize,
    pub progress: u64,
    pub stage: Puzzle5dImportStage,
    input:Option<semio_plugin::ArtifactReservedToolInput>,
    input_captured:bool,
    media_json: Option<String>,
    geometry_import: geometry::GeometryCatalogImport,
    pub fragment: Option<Value>,
    pub catalogs: crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCatalogs,
    had_catalogs: bool,
    catalog_changed: bool,
    pub compatibility: Vec<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCompatibility>,
    compatibility_read: Option<Puzzle5dCompatibilityRead>,
    compatibility_pending: Option<Puzzle5dCompatibility>,
    compatibility_clone: Option<Puzzle5dCompatibilityClone>,
    part_index: Vec<(String, usize)>,
    grip_index: Vec<(String, usize)>,
    compatibility_index: Vec<((String, String), usize)>,
    mutation_pages: [Vec<Puzzle5dMutation>; PUZZLE5D_IMPORT_MUTATION_PAGES],
    rewrite_mutations: Option<Vec<Puzzle5dMutation>>,
    rewrite: Option<Puzzle5dRewrite>,
    pub cursor: usize,
    pub nested_cursor: usize,
    pub decoded_items: usize,
    rope_index: usize,
    fastener_offset: usize,
    fastener_matches: usize,
    current_part: Option<crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind>,
    pub pending_completion_rejection: Option<semio_plugin::app::ArtifactToolCompletionRejection<EditorApp<Puzzle5dPlayApp>>>,
    pub completed: bool,
    pub outbox: crate::puzzle_job::JobOutbox,
    pub closing: bool,
    close_staged:bool,
    pub owners: crate::puzzle_job::WorkClosing<Puzzle5dImportOwners>,
}

fn puzzle5d_import_vec3(value: Option<&Value>) -> Result<[f64; 3], &'static str> {
    let values = value.and_then(Value::as_array).ok_or("puzzle5d kit:in vector is not an array")?;
    if values.len() != 3 {
        return Err("puzzle5d kit:in vector must contain exactly three coordinates");
    }
    let mut result = [0.0; 3];
    for (index, target) in result.iter_mut().enumerate() {
        *target = values.get(index).and_then(Value::as_f64).filter(|value| value.is_finite()).ok_or("puzzle5d kit:in vector contains a non-finite coordinate")?;
    }
    Ok(result)
}

fn puzzle5d_import_keys_are(value: &Value, allowed: &[&str]) -> bool {
    value.as_object().is_some_and(|object| object.iter().all(|(key, _)| allowed.contains(&key)))
}

fn block5d_text<'a>(row: &'a Value, key: &str, nonempty: bool) -> Result<&'a str, &'static str> {
    row.get(key).and_then(Value::as_str).filter(|value| !nonempty || !value.is_empty()).ok_or("puzzle5d kit:in block5d missing or invalid text")
}

fn block5d_rope_reference(
    reference: &str,
    ropes: &[crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogRopeKind],
) -> Result<Option<usize>, &'static str> {
    if reference.is_empty() { return Ok(None); }
    if reference.len() > 2048 || reference.chars().count() > 512 { return Err("puzzle5d kit:in block5d rope kind exceeds text limit"); }
    let mut matching = ropes.iter().enumerate().filter(|(_, rope)| rope.id == reference);
    let (index, _) = matching.next().ok_or("puzzle5d kit:in block5d rope kind is unresolved")?;
    if matching.next().is_some() { return Err("puzzle5d kit:in block5d rope kind is ambiguous"); }
    Ok(Some(index))
}

fn block5d_fastener_chunk(reference: &str, candidate: &str, offset: usize) -> Option<bool> {
    if reference.len() != candidate.len() { return Some(false); }
    let end = offset.saturating_add(1024).min(reference.len());
    if reference.as_bytes()[offset..end] != candidate.as_bytes()[offset..end] { return Some(false); }
    (end == reference.len()).then_some(true)
}

fn block5d_optional_text<'a>(row: &'a Value, key: &str, nonempty: bool) -> Result<Option<&'a str>, &'static str> {
    match row.get(key) {
        Some(Value::Null) => Ok(None),
        Some(value) => value.as_str().filter(|value| !nonempty || !value.is_empty()).map(Some).ok_or("puzzle5d kit:in block5d invalid optional text"),
        None => Err("puzzle5d kit:in block5d missing optional text"),
    }
}

fn puzzle5d_decode_import_fragment(media_json: &str) -> Result<Value, String> {
    if media_json.len() > PUZZLE5D_IMPORT_MEDIA_BYTES {
        return Err("puzzle5d kit:in payload exceeds its predecode cap".into());
    }
    parse(media_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

fn rewrite_value_fits(value: &DslValue, depth: usize, remaining: &mut usize) -> Option<()> {
    if depth == 0 {
        return None;
    }
    *remaining = remaining.checked_sub(size_of::<DslValue>())?;
    match value {
        DslValue::String(text) => *remaining = remaining.checked_sub(text.len())?,
        DslValue::Bytes(_) => return None,
        DslValue::Array(items) => {
            for item in items {
                rewrite_value_fits(item, depth - 1, remaining)?;
            }
        }
        DslValue::Object(fields) => {
            for (key, item) in fields.iter() {
                *remaining = remaining.checked_sub(size_of::<String>().saturating_add(key.len()))?;
                rewrite_value_fits(item, depth - 1, remaining)?;
            }
        }
        DslValue::Null | DslValue::Bool(_) | DslValue::Number(_) => {}
    }
    Some(())
}

fn puzzle5d_rewrite_import(snapshot: &crate::Puzzle5dSnapshot, media: &Media) -> Result<Puzzle5dRewrite, String> {
    use semio_plugin::MediaPayload;
    if media.media_type != REWRITE_MEDIA_TYPE {
        return Err("puzzle5d rewrite:in requires trinity.rewrite.invocation media".into());
    }
    let invocation = match &media.payload {
        MediaPayload::Structured { schema, json } if schema == REWRITE_MEDIA_SCHEMA => decode_invocation(json),
        MediaPayload::Intrinsic { schema, value } if schema == REWRITE_MEDIA_SCHEMA => {
            let mut remaining = REWRITE_MEDIA_MAX_BYTES;
            rewrite_value_fits(value, DSL_VALUE_CLONE_MAXIMUM_DEPTH, &mut remaining)
                .ok_or("puzzle5d rewrite:in payload exceeds its predecode cap")?;
            decode_invocation_value(value)
        }
        _ => return Err("puzzle5d rewrite:in requires trinity.rewrite.invocation media".into()),
    }.map_err(|error| format!("puzzle5d rewrite:in: {error}"))?;
    let catalog_extent = snapshot.kind_catalogs_extra.as_ref().map_or(0, |catalog| {
        catalog.parts.iter().fold(catalog.parts.len() + catalog.grips.len() + catalog.fasteners.len() + catalog.ropes.len(), |total, part| {
            total.saturating_add(part.grips.len())
        })
    });
    let base_extent = snapshot.fasteners.len() + snapshot.target_volumes.len() + snapshot.kind_compatibility.len() + catalog_extent;
    let extent = snapshot.parts.iter().try_fold(base_extent, |total, part| {
        let total = total.saturating_add(1).saturating_add(part.grips.len());
        (total <= MAX_REWRITE_GRAPH_ITEMS).then_some(total)
    });
    if extent.is_none_or(|extent| extent > MAX_REWRITE_GRAPH_ITEMS) {
        return Err("puzzle5d rewrite:in graph exceeds its item cap".into());
    }
    let catalogs = kind_catalogs_of(&snapshot.kind_catalogs, &snapshot.kind_catalogs_extra).unwrap_or_default();
    start_puzzle5d_rewrite(snapshot, &catalogs, &invocation.rule, &invocation.bindings)
        .map_err(|error| format!("puzzle5d rewrite:in: {error}"))
}

type Puzzle5dImportCatalogExtra = semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dKindCatalogsExtra;

fn puzzle5d_kind_catalog_counts(has_catalog: bool, extra: Option<&Puzzle5dImportCatalogExtra>, compatibility: usize) -> [usize; 5] {
    let mut counts = [0, 0, 0, 0, compatibility];
    if let Some(extra) = extra.filter(|_| has_catalog) {
        counts[..4].copy_from_slice(&[extra.parts.len(), extra.grips.len(), extra.fasteners.len(), extra.ropes.len()]);
    }
    counts
}

/// 📏️ Bounds the catalog projection for either retained import path.
pub fn puzzle5d_geometry_catalog_fits(snapshot: &Puzzle5dPlaySnapshot) -> bool {
    puzzle5d_snapshot_catalog_counts(snapshot).iter().all(|count| *count <= PUZZLE5D_IMPORT_SEMANTIC_ITEMS)
}

fn puzzle5d_snapshot_catalog_counts(snapshot: &Puzzle5dPlaySnapshot) -> [usize; 5] {
    let typed = snapshot.typed();
    puzzle5d_kind_catalog_counts(typed.kind_catalogs.is_some(), typed.kind_catalogs_extra.as_ref(), typed.kind_compatibility.len())
}

#[cfg(test)]
#[path = "🧪️tests/catalog-counts.rs"]
mod catalog_count_tests;

impl Default for Puzzle5dImportJob {
    fn default()->Self{
        Self {
            raw_cursor: 0,
            raw_page: [0; PUZZLE5D_RESERVED_PAGE_BYTES],
            raw_page_len: 0,
            progress: 0,
            stage: Puzzle5dImportStage::Envelope,
            input:None,
            input_captured:false,
            media_json:None,
            geometry_import: Default::default(),
            fragment: None,
            catalogs: Default::default(),
            had_catalogs: false,
            catalog_changed: false,
            compatibility: Vec::new(),
            compatibility_read: None,
            compatibility_pending: None,
            compatibility_clone: None,
            part_index: Vec::new(),
            grip_index: Vec::new(),
            compatibility_index: Vec::new(),
            mutation_pages: std::array::from_fn(|_| Vec::new()),
            rewrite_mutations: None,
            rewrite: None,
            cursor: 0,
            nested_cursor: 0,
            decoded_items: 0,
            rope_index: 0,
            fastener_offset: 0,
            fastener_matches: 0,
            current_part: None,
            pending_completion_rejection: None,
            completed: false,
            outbox: Default::default(),
            closing: false,
            close_staged:false,
            owners: Default::default(),
        }
    }
}

impl Puzzle5dImportJob {

    pub fn checkpoint(&self) -> crate::puzzle_job::JobTurn {
        puzzle5d_import_checkpoint(self.stage as u8, self.cursor, self.nested_cursor, self.decoded_items, self.progress)
    }

    fn is_block5d(&self) -> bool {
        self.fragment.as_ref().and_then(|value| value.get("schema")).and_then(Value::as_str) == Some("block5d.catalog.v1")
    }

    pub fn rows(&self, key: &str) -> &[Value] {
        let key = if self.is_block5d() { match key { "objectKinds" => "parts", "vortexKinds" => "grips", _ => key } } else { key };
        self.fragment.as_ref().and_then(|value| value.get(key)).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
    }

    fn snapshot_rows(&self,snapshot:&Puzzle5dPlaySnapshot,parent: &str, key: &str) -> Vec<Value> {
        let projection=puzzle5d_editor_projection(snapshot);projection.get(parent).and_then(|value|value.get(key)).and_then(Value::as_array).cloned().unwrap_or_default()
    }

    fn snapshot_kind_compatibility_rows(&self,snapshot:&Puzzle5dPlaySnapshot) -> Vec<Value> {
        let projection=puzzle5d_editor_projection(snapshot);projection.get("kindCompatibility").and_then(Value::as_array).cloned().unwrap_or_default()
    }

    fn push_mutation(&mut self, mutation: Puzzle5dMutation) -> Result<(), &'static str> {
        let mutation_count = self.mutation_pages.iter().map(Vec::len).sum::<usize>();
        if mutation_count >= PUZZLE5D_IMPORT_MUTATION_ITEMS {
            return Err("puzzle5d kit:in mutation limit exceeded");
        }
        let page_index = mutation_count / PUZZLE5D_IMPORT_MUTATIONS_PER_PAGE;
        let Some(page) = self.mutation_pages.get_mut(page_index) else {
            return Err("puzzle5d kit:in mutation page limit exceeded");
        };
        if page.len() == page.capacity() {
            return Err("puzzle5d kit:in mutation page reserve exhausted");
        }
        page.push(mutation);
        Ok(())
    }
}

impl Puzzle5dImportJob {
    pub fn turn(&mut self,request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle5dPlayApp>>,cx: &mut StepContext<'_>) -> crate::puzzle_job::JobTurn {
        let snapshot=request.snapshot.as_ref();
        if self.closing || cx.is_cancelled() {
            return crate::puzzle_job::JobTurn::Cancelled;
        }
        if self.pending_completion_rejection.is_some() {
            return puzzle5d_job_fault("puzzle5d import completion remains rejected");
        }
        match self.stage {
            Puzzle5dImportStage::Envelope => {
                if let Some(outcome) = puzzle5d_step_envelope(&request.raw_wire, &mut self.raw_cursor, &mut self.raw_page, &mut self.raw_page_len, &mut self.progress, cx) {
                    return outcome;
                }
                self.stage = Puzzle5dImportStage::Decode;
            }
            Puzzle5dImportStage::Decode => { if let Some(outcome) = self.turn_decode(snapshot) { return outcome; } }
            Puzzle5dImportStage::CensusParts => { if let Some(outcome) = self.turn_census_parts() { return outcome; } }
            Puzzle5dImportStage::ReserveCatalogParts => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[0].saturating_add(self.rows("objectKinds").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.catalogs.parts.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in part catalog reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveCatalogGrips;
            }
            Puzzle5dImportStage::ReserveCatalogGrips => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[1].saturating_add(self.rows("vortexKinds").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.catalogs.grips.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in grip catalog reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveCatalogFasteners;
            }
            Puzzle5dImportStage::ReserveCatalogFasteners => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[2];
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.catalogs.fasteners.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in fastener catalog reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveCatalogRopes;
            }
            Puzzle5dImportStage::ReserveCatalogRopes => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[3];
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.catalogs.ropes.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in rope catalog reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveCompatibility;
            }
            Puzzle5dImportStage::ReserveCompatibility => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[4].saturating_add(self.rows("kindCompatibility").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.compatibility.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in compatibility reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReservePartIndex;
            }
            Puzzle5dImportStage::ReservePartIndex => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[0].saturating_add(self.rows("objectKinds").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.part_index.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in part index reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveGripIndex;
            }
            Puzzle5dImportStage::ReserveGripIndex => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[1].saturating_add(self.rows("vortexKinds").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.grip_index.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in grip index reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveCompatibilityIndex;
            }
            Puzzle5dImportStage::ReserveCompatibilityIndex => {
                let capacity = puzzle5d_snapshot_catalog_counts(snapshot)[4].saturating_add(self.rows("kindCompatibility").len());
                if capacity > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || self.compatibility_index.try_reserve_exact(capacity).is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in compatibility index reserve rejected");
                }
                self.stage = Puzzle5dImportStage::ReserveMutations;
                self.nested_cursor = 0;
            }
            Puzzle5dImportStage::ReserveMutations => { if let Some(outcome) = self.turn_reserve_mutations() { return outcome; } }
            Puzzle5dImportStage::LoadCatalogParts => {
                if let Some(row) = self.snapshot_rows(snapshot,"kindCatalogs", "parts").get(self.cursor) {
                    let parsed = match <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(row)) {
                        Ok(parsed) => parsed,
                        Err(error) => return puzzle5d_job_fault(error.to_string()),
                    };
                    self.catalogs.parts.push(parsed);
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::LoadCatalogGrips;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::LoadCatalogGrips => {
                if let Some(row) = self.snapshot_rows(snapshot,"kindCatalogs", "grips").get(self.cursor) {
                    let parsed = match <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogGripKind as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(row)) {
                        Ok(parsed) => parsed,
                        Err(error) => return puzzle5d_job_fault(error.to_string()),
                    };
                    self.catalogs.grips.push(parsed);
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::LoadCatalogFasteners;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::LoadCatalogFasteners => {
                if let Some(row) = self.snapshot_rows(snapshot,"kindCatalogs", "fasteners").get(self.cursor) {
                    let parsed = match <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogFastenerKind as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(row)) {
                        Ok(parsed) => parsed,
                        Err(error) => return puzzle5d_job_fault(error.to_string()),
                    };
                    self.catalogs.fasteners.push(parsed);
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::LoadCatalogRopes;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::LoadCatalogRopes => {
                if let Some(row) = self.snapshot_rows(snapshot,"kindCatalogs", "ropes").get(self.cursor) {
                    let parsed = match <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogRopeKind as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(row)) {
                        Ok(parsed) => parsed,
                        Err(error) => return puzzle5d_job_fault(error.to_string()),
                    };
                    self.catalogs.ropes.push(parsed);
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::LoadCompatibility;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::LoadCompatibility => unreachable!("compatibility is loaded by the captured-read owner"),
            Puzzle5dImportStage::IndexParts => {
                if let Some(row) = self.catalogs.parts.get(self.cursor) {
                    self.part_index.push((row.id.clone(), self.cursor));
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::IndexGrips;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::IndexGrips => {
                if let Some(row) = self.catalogs.grips.get(self.cursor) {
                    self.grip_index.push((row.id.clone(), self.cursor));
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::IndexCompatibility;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::IndexCompatibility => {
                if let Some(row) = self.compatibility.get(self.cursor) {
                    self.compatibility_index.push(((row.source.clone(), row.target.clone()), self.cursor));
                    self.cursor += 1;
                } else {
                    self.stage = Puzzle5dImportStage::Parts;
                    self.cursor = 0;
                }
            }
            Puzzle5dImportStage::Parts => { if let Some(outcome) = self.turn_parts() { return outcome; } }
            Puzzle5dImportStage::PartReserve => {
                let block5d = self.is_block5d();
                let grip_count = self.rows("objectKinds").get(self.cursor).and_then(|row| row.get(if block5d { "representations" } else { "vortices" })).and_then(Value::as_array).map_or(0, Vec::len);
                let Some(part) = self.current_part.as_mut() else {
                    return puzzle5d_job_fault("puzzle5d kit:in lost its part before nested reserve");
                };
                let reserved = if block5d { part.representations.try_reserve_exact(grip_count) } else { part.grips.try_reserve_exact(grip_count) };
                if grip_count > PUZZLE5D_IMPORT_SEMANTIC_ITEMS || reserved.is_err() {
                    return puzzle5d_job_fault("puzzle5d kit:in nested row reserve rejected");
                }
                self.stage = if block5d { Puzzle5dImportStage::BlockRepresentations } else { Puzzle5dImportStage::PartVortices };
            }
            Puzzle5dImportStage::PartVortices => { if let Some(outcome) = self.turn_part_vortices() { return outcome; } }
            Puzzle5dImportStage::BlockRepresentations => { if let Some(outcome) = self.turn_block_representations() { return outcome; } }
            Puzzle5dImportStage::PartPublish => {
                let Some(next) = self.current_part.take() else {
                    return puzzle5d_job_fault("puzzle5d kit:in lost its completed part owner");
                };
                let id = next.id.clone();
                match self.part_index.iter().find_map(|(candidate, index)| (candidate == &id).then_some(*index)) {
                    Some(index) if self.is_block5d() && self.catalogs.parts[index] == next => {}
                    Some(_) if self.is_block5d() => return puzzle5d_job_fault("puzzle5d kit:in block5d part identity conflicts with the catalog"),
                    Some(index) => { self.catalogs.parts[index] = next; self.catalog_changed = true; }
                    None => {
                        self.part_index.push((id, self.catalogs.parts.len()));
                        self.catalogs.parts.push(next);
                        self.catalog_changed = true;
                    }
                }
                self.cursor += 1;
                self.stage = Puzzle5dImportStage::Parts;
            }
            Puzzle5dImportStage::Grips => { if let Some(outcome) = self.turn_grips() { return outcome; } }
            Puzzle5dImportStage::BlockFastener => { if let Some(outcome) = self.turn_block_fastener() { return outcome; } }
            Puzzle5dImportStage::BlockGripPublish => { if let Some(outcome) = self.turn_block_grips() { return outcome; } }
            Puzzle5dImportStage::Compatibility => { if let Some(outcome) = self.turn_compatibility() { return outcome; } }
            Puzzle5dImportStage::CatalogMutation => {
                if self.catalog_changed {
                    let catalog = self.geometry_import.take_output().unwrap_or_else(|| std::mem::take(&mut self.catalogs));
                    let mutation = crate::standards::v1::subsets::any::schema::mutations::replace_kind_catalogs(Some(catalog));
                    if let Err(error) = self.push_mutation(mutation) {
                        return puzzle5d_job_fault(error);
                    }
                    self.catalog_changed = false;
                }
                for mutation in self.geometry_import.take_rule_mutations() {
                    if let Err(error) = self.push_mutation(mutation) { return puzzle5d_job_fault(error); }
                }
                self.stage = Puzzle5dImportStage::Complete;
            }
            Puzzle5dImportStage::GeometryBase => {
                let current = snapshot.typed();
                let base = kind_catalogs_of(&current.kind_catalogs, &current.kind_catalogs_extra).unwrap_or_default();
                if let Err(message) = self.geometry_import.set_base(base, &current.kind_compatibility) {
                    return puzzle5d_job_fault(message);
                }
                self.stage = Puzzle5dImportStage::GeometryMerge;
            }
            Puzzle5dImportStage::GeometryMerge => return crate::puzzle_job::JobTurn::Yield,
            Puzzle5dImportStage::Complete => return self.turn_complete(request),
            Puzzle5dImportStage::RewritePlan => {
                cx.set_stage("puzzle5d-rewrite-plan");
                if let Some(outcome) = self.turn_rewrite() { return outcome; }
            }
        }
        self.progress = self.progress.saturating_add(1);
        cx.consume_fuel(1);
        self.checkpoint()
    }

    /// 🧱️ Decodes one record of the imported snapshot.
    fn turn_decode(&mut self,snapshot:&Puzzle5dPlaySnapshot) -> Option<crate::puzzle_job::JobTurn> {
        let Some(semio_plugin::ArtifactReservedToolInput::Media{port,media})=self.input.as_ref()else{return Some(puzzle5d_job_fault("puzzle5d import requires its original media owner"))};
        if port == PUZZLE5D_REWRITE_INPUT_PORT {
            match puzzle5d_rewrite_import(snapshot.typed(), media) {
                Ok(rewrite) => self.rewrite = Some(rewrite),
                Err(error) => return Some(puzzle5d_job_fault(error)),
            }
            self.stage = Puzzle5dImportStage::RewritePlan;
            return None;
        }
        if port != "kit:in" && port != geometry::media::GEOMETRY_5D_PORT && port != geometry::media::GEOMETRY_BUNDLE_PORT {
            return Some(puzzle5d_job_fault("puzzle5d import requires a catalog or rewrite input"));
        }
        if port == geometry::media::GEOMETRY_BUNDLE_PORT && !matches!(&media.payload, semio_plugin::MediaPayload::Intrinsic { schema, .. } if schema == geometry::media::GEOMETRY_BUNDLE_SCHEMA) {
            return Some(puzzle5d_job_fault("puzzle5d bundle input requires an intrinsic geometry bundle"));
        }
        if matches!(&media.payload,
            semio_plugin::MediaPayload::Structured { schema, .. } | semio_plugin::MediaPayload::Intrinsic { schema, .. }
                if schema == geometry::media::GEOMETRY_MEDIA_SCHEMA || schema == geometry::media::GEOMETRY_BUNDLE_SCHEMA)
        {
            if !puzzle5d_geometry_catalog_fits(snapshot) {
                return Some(puzzle5d_job_fault("puzzle5d geometry import exceeds the catalog row limit"));
            }
            let input = self.input.as_ref().expect("media input checked");
            let candidate = if matches!(&media.payload, semio_plugin::MediaPayload::Intrinsic { schema, .. } if schema == geometry::media::GEOMETRY_BUNDLE_SCHEMA) {
                geometry::media::geometry_bundle_bytes(input).map_err(|error| error.message)
                    .and_then(|bytes| geometry::prepare_block5d_geometry_bundle(bytes).map_err(Into::into))
            } else {
                geometry::media::geometry_media_text(input).map_err(|error| error.message)
                    .and_then(|json| geometry::prepare_block5d_geometry_catalog(json).map_err(Into::into))
            };
            match candidate {
                Ok(catalog) => self.geometry_import.set_input(catalog),
                Err(message) => return Some(puzzle5d_job_fault(message)),
            }
            self.stage = Puzzle5dImportStage::ReserveMutations;
            self.nested_cursor = 0;
            return None;
        }
        if port == geometry::media::GEOMETRY_5D_PORT {
            return Some(puzzle5d_job_fault("puzzle5d 5D catalog requires the geometry schema"));
        }
        if self.media_json.is_none(){if let semio_plugin::MediaPayload::Intrinsic{value,..}=&media.payload{self.media_json=Some(semio_framework_pack_json::to_json_string(value));}}
        let media_json=match &media.payload{
            semio_plugin::MediaPayload::Structured{json,..}=>json.as_str(),
            semio_plugin::MediaPayload::Intrinsic{..}=>self.media_json.as_deref().unwrap(),
            semio_plugin::MediaPayload::Binary{..}=>return Some(puzzle5d_job_fault("puzzle5d kit:in requires a structured payload")),
        };
        let fragment = match puzzle5d_decode_import_fragment(media_json) {
            Ok(fragment) => fragment,
            Err(error) => return Some(puzzle5d_job_fault(error)),
        };
        self.fragment=Some(fragment);let fragment=self.fragment.as_ref().unwrap();
        let block5d = fragment.get("schema").and_then(Value::as_str) == Some("block5d.catalog.v1");
        let keys: &[&str] = if block5d { &["parts", "grips"] } else { &["objectKinds", "vortexKinds", "cableKinds", "attractionKinds", "kindCompatibility"] };
        let fragment_items = keys.iter().try_fold(0usize, |total, key| total.checked_add(fragment.get(key).and_then(Value::as_array).map_or(0, Vec::len)));
        let snapshot_items = puzzle5d_snapshot_catalog_counts(snapshot).into_iter().try_fold(0usize, usize::checked_add);
        self.decoded_items = match fragment_items.and_then(|fragment_items| snapshot_items.and_then(|snapshot_items| fragment_items.checked_add(snapshot_items))) {
            Some(items) if items <= PUZZLE5D_IMPORT_DECODED_ITEMS => items,
            _ => return Some(puzzle5d_job_fault("puzzle5d kit:in decoded item limit exceeded")),
        };
        if fragment.as_object().is_none() {
            return Some(puzzle5d_job_fault("puzzle5d kit:in root must be an object"));
        }
        if block5d {
            if !puzzle5d_import_keys_are(fragment, &["schema", "parts", "grips"]) || fragment.get("parts").and_then(Value::as_array).is_none_or(|rows| rows.len() != 1) || fragment.get("grips").and_then(Value::as_array).is_none_or(|rows| rows.len() > PUZZLE5D_IMPORT_SEMANTIC_ITEMS) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in invalid block5d catalog envelope"));
            }
            self.had_catalogs = snapshot.typed().kind_catalogs.is_some();
            self.catalog_changed = !self.had_catalogs;
            self.stage = Puzzle5dImportStage::CensusParts;
            self.cursor = 0;
            return None;
        }
        if !puzzle5d_import_keys_are(&fragment, &["schema", "objectKinds", "vortexKinds", "cableKinds", "attractionKinds", "kindCompatibility"]) {
            return Some(puzzle5d_job_fault("puzzle5d kit:in root contains an unknown field"));
        }
        if fragment.get("schema").is_some_and(|value| value.as_str() != Some("manifest")) {
            return Some(puzzle5d_job_fault("puzzle5d kit:in schema must be manifest when present"));
        }
        if ["objectKinds", "vortexKinds", "cableKinds", "attractionKinds", "kindCompatibility"].into_iter().any(|key| fragment.get(key).is_some_and(|value| value.as_array().is_none())) {
            return Some(puzzle5d_job_fault("puzzle5d kit:in collection must be an array"));
        }
        if ["objectKinds", "vortexKinds", "cableKinds", "attractionKinds", "kindCompatibility"].into_iter().any(|key| fragment.get(key).and_then(Value::as_array).is_some_and(|rows| rows.len() > PUZZLE5D_IMPORT_SEMANTIC_ITEMS)) {
            return Some(puzzle5d_job_fault("puzzle5d kit:in collection exceeds its fixed-page descriptor cap"));
        }
        if ["cableKinds", "attractionKinds"].into_iter().any(|key| fragment.get(key).and_then(Value::as_array).is_some_and(|rows| !rows.is_empty())) {
            return Some(puzzle5d_job_fault("puzzle5d kit:in cannot silently discard unmapped cable or attraction kinds"));
        }
        self.had_catalogs = snapshot.typed().kind_catalogs.is_some();
        self.catalog_changed = !self.had_catalogs;
        self.stage = Puzzle5dImportStage::CensusParts;
        self.cursor = 0;
        None
    }

    fn turn_rewrite(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let Some(rewrite) = self.rewrite.as_mut() else {
            return Some(puzzle5d_job_fault("puzzle5d rewrite:in lost its rewrite run"));
        };
        match rewrite.advance(REWRITE_TURN_BUDGET) {
            Ok(Puzzle5dTurn::Running { .. }) => None,
            Ok(Puzzle5dTurn::Done(mutations)) => {
                self.rewrite_mutations = Some(mutations);
                self.rewrite = None;
                self.stage = Puzzle5dImportStage::Complete;
                None
            }
            Err(error) => Some(puzzle5d_job_fault(format!("puzzle5d rewrite:in: {error}"))),
        }
    }

    /// 🪵️ Counts the parts of the imported snapshot.
    fn turn_census_parts(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        if let Some(row) = self.rows("objectKinds").get(self.cursor) {
            if self.is_block5d() {
                if !puzzle5d_import_keys_are(row, &["id", "name", "label", "description", "icon", "unit", "representations"]) {
                    return Some(puzzle5d_job_fault("puzzle5d kit:in block5d part contains an unknown field"));
                }
                let Some(rows) = row.get("representations").and_then(Value::as_array) else { return Some(puzzle5d_job_fault("puzzle5d kit:in block5d representations must be an array")); };
                if rows.len() > PUZZLE5D_IMPORT_SEMANTIC_ITEMS { return Some(puzzle5d_job_fault("puzzle5d kit:in representation limit exceeded")); }
                self.decoded_items = match self.decoded_items.checked_add(rows.len()) { Some(items) if items <= PUZZLE5D_IMPORT_DECODED_ITEMS => items, _ => return Some(puzzle5d_job_fault("puzzle5d kit:in nested item limit exceeded")) };
                self.cursor += 1;
                return None;
            }
            if !puzzle5d_import_keys_are(row, &["id", "name", "label", "meshUrl", "vortices"]) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in object kind contains an unknown field"));
            }
            if row.get("vortices").is_some_and(|value| value.as_array().is_none()) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in object-kind vortices must be an array"));
            }
            let vortices = row.get("vortices").and_then(Value::as_array).map_or(0, Vec::len);
            if vortices > PUZZLE5D_IMPORT_SEMANTIC_ITEMS {
                return Some(puzzle5d_job_fault("puzzle5d kit:in vortex collection exceeds its fixed-page descriptor cap"));
            }
            self.decoded_items = match self.decoded_items.checked_add(vortices) {
                Some(items) if items <= PUZZLE5D_IMPORT_DECODED_ITEMS => items,
                _ => return Some(puzzle5d_job_fault("puzzle5d kit:in nested vortex item limit exceeded")),
            };
            self.cursor += 1;
        } else {
            self.stage = Puzzle5dImportStage::ReserveCatalogParts;
            self.cursor = 0;
        }
        None
    }

    /// 🔩️ Reserves the mutation slots of the import.
    fn turn_reserve_mutations(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let capacity = self.rows("kindCompatibility").len().saturating_mul(2).saturating_add(self.geometry_import.rule_count()).saturating_add(1);
        if capacity > PUZZLE5D_IMPORT_MUTATION_ITEMS {
            return Some(puzzle5d_job_fault("puzzle5d kit:in mutation reserve rejected"));
        }
        let page_start = self.nested_cursor.saturating_mul(PUZZLE5D_IMPORT_MUTATIONS_PER_PAGE);
        if page_start < capacity {
            let page_items = capacity.saturating_sub(page_start).min(PUZZLE5D_IMPORT_MUTATIONS_PER_PAGE);
            let Some(page) = self.mutation_pages.get_mut(self.nested_cursor) else {
                return Some(puzzle5d_job_fault("puzzle5d kit:in mutation page reserve rejected"));
            };
            if page.try_reserve_exact(page_items).is_err() {
                return Some(puzzle5d_job_fault("puzzle5d kit:in mutation page reserve rejected"));
            }
            self.nested_cursor += 1;
            return Some(self.checkpoint());
        }
        self.stage = if self.geometry_import.has_input() {
            Puzzle5dImportStage::GeometryBase
        } else {
            Puzzle5dImportStage::LoadCatalogParts
        };
        self.cursor = 0;
        self.nested_cursor = 0;
        None
    }

    /// ⚙️ Builds one part of the imported snapshot.
    fn turn_parts(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        if self.is_block5d() { return self.turn_block_part(); }
        if let Some(row) = self.rows("objectKinds").get(self.cursor) {
            let id = match row.get("id").and_then(Value::as_str) {
                Some(value) => value.to_string(),
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in object kind lacks id")),
            };
            let name = match row.get("name").and_then(Value::as_str) {
                Some(value) => value.to_string(),
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in object kind lacks name")),
            };
            let label = match row.get("label").and_then(Value::as_str) {
                Some(value) => value.to_string(),
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in object kind lacks label")),
            };
            let mesh_url = row.get("meshUrl").and_then(Value::as_str).map(str::to_string);
            self.current_part = Some(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind {
                id,
                name,
                label,
                representations: mesh_url.map(|url| vec![crate::standards::v1::subsets::any::schema::document_records::Puzzle5dRepresentation { id: "mesh".into(), name: "mesh".into(), url, mime: "model/gltf-binary".into(), ..Default::default() }]).unwrap_or_default(),
                grips: Vec::new(),
                ..Default::default()
            });
            self.nested_cursor = 0;
            self.stage = Puzzle5dImportStage::PartReserve;
        } else {
            self.stage = Puzzle5dImportStage::Grips;
            self.cursor = 0;
        }
        None
    }

    fn turn_block_part(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let Some(row) = self.rows("objectKinds").get(self.cursor) else {
            self.stage = Puzzle5dImportStage::Grips;
            self.cursor = 0;
            return None;
        };
        let parsed = (|| -> Result<_, &'static str> {
            Ok(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogPartKind {
                id: block5d_text(row, "id", true)?.into(),
                name: block5d_text(row, "name", false)?.into(),
                label: block5d_text(row, "label", false)?.into(),
                description: block5d_text(row, "description", false)?.into(),
                icon: block5d_optional_text(row, "icon", true)?.unwrap_or_default().into(),
                unit: block5d_optional_text(row, "unit", true)?.unwrap_or_default().into(),
                ..Default::default()
            })
        })();
        self.current_part = match parsed { Ok(part) => Some(part), Err(error) => return Some(puzzle5d_job_fault(error)) };
        self.nested_cursor = 0;
        self.stage = Puzzle5dImportStage::PartReserve;
        None
    }

    fn turn_block_representations(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let row = self.rows("objectKinds").get(self.cursor).and_then(|part| part.get("representations")).and_then(Value::as_array).and_then(|rows| rows.get(self.nested_cursor));
        let Some(row) = row else { self.stage = Puzzle5dImportStage::PartPublish; return None; };
        let parsed = (|| -> Result<_, &'static str> {
            if !puzzle5d_import_keys_are(row, &["id", "name", "url", "tags", "lod", "description"]) { return Err("puzzle5d kit:in block5d representation contains an unknown field"); }
            let tags = row.get("tags").and_then(Value::as_array).ok_or("puzzle5d kit:in block5d tags must be an array")?;
            if tags.len() > PUZZLE5D_IMPORT_SEMANTIC_ITEMS { return Err("puzzle5d kit:in block5d tag limit exceeded"); }
            let tags = tags.iter().map(|value| value.as_str().map(str::to_string).ok_or("puzzle5d kit:in block5d tag must be text")).collect::<Result<Vec<_>, _>>()?;
            Ok(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dRepresentation {
                id: block5d_text(row, "id", true)?.into(),
                name: block5d_text(row, "name", false)?.into(),
                url: block5d_text(row, "url", true)?.into(),
                tags,
                lod: block5d_optional_text(row, "lod", false)?.map(str::to_string),
                description: block5d_text(row, "description", false)?.into(),
                ..Default::default()
            })
        })();
        let representation = match parsed { Ok(value) => value, Err(error) => return Some(puzzle5d_job_fault(error)) };
        self.decoded_items = match self.decoded_items.checked_add(representation.tags.len()) {
            Some(items) if items <= PUZZLE5D_IMPORT_DECODED_ITEMS => items,
            _ => return Some(puzzle5d_job_fault("puzzle5d kit:in nested tag item limit exceeded")),
        };
        let Some(part) = self.current_part.as_mut() else { return Some(puzzle5d_job_fault("puzzle5d kit:in lost block5d part")); };
        if part.representations.iter().any(|entry| entry.id == representation.id) { return Some(puzzle5d_job_fault("puzzle5d kit:in duplicate block5d representation id")); }
        part.representations.push(representation);
        self.nested_cursor += 1;
        None
    }

    fn turn_block_grips(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let Some(row) = self.rows("vortexKinds").get(self.cursor) else { self.stage = Puzzle5dImportStage::Compatibility; self.cursor = 0; return None; };
        let parsed = (|| -> Result<_, &'static str> {
            if !puzzle5d_import_keys_are(row, &["id", "name", "label", "color", "defaultRopeKind"]) { return Err("puzzle5d kit:in block5d grip contains an unknown field"); }
            Ok(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogGripKind {
                id: block5d_text(row, "id", true)?.into(),
                name: block5d_text(row, "name", false)?.into(),
                label: Some(block5d_text(row, "label", false)?.into()),
                color: block5d_text(row, "color", false)?.into(),
                default_rope_kind: block5d_text(row, "defaultRopeKind", false)?.into(),
                ..Default::default()
            })
        })();
        let next = match parsed { Ok(value) => value, Err(error) => return Some(puzzle5d_job_fault(error)) };
        if self.stage == Puzzle5dImportStage::Grips {
            let rope = match block5d_rope_reference(&next.default_rope_kind, &self.catalogs.ropes) { Ok(value) => value, Err(error) => return Some(puzzle5d_job_fault(error)) };
            if let Some(index) = rope.filter(|index| !self.catalogs.ropes[*index].default_fastener_kind.is_empty()) {
                self.rope_index = index;
                self.nested_cursor = 0;
                self.fastener_offset = 0;
                self.fastener_matches = 0;
                self.stage = Puzzle5dImportStage::BlockFastener;
                return None;
            }
        }
        if self.rows("vortexKinds").iter().take(self.cursor).any(|other| other.get("id").and_then(Value::as_str) == Some(next.id.as_str())) { return Some(puzzle5d_job_fault("puzzle5d kit:in duplicate block5d grip id")); }
        match self.grip_index.iter().find_map(|(id, index)| (id == &next.id).then_some(*index)) {
            Some(index) if self.catalogs.grips[index] == next => {}
            Some(_) => return Some(puzzle5d_job_fault("puzzle5d kit:in block5d grip identity conflicts with the catalog")),
            None => { self.grip_index.push((next.id.clone(), self.catalogs.grips.len())); self.catalogs.grips.push(next); self.catalog_changed = true; }
        }
        self.cursor += 1;
        self.stage = Puzzle5dImportStage::Grips;
        None
    }

    fn turn_block_fastener(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let reference = &self.catalogs.ropes[self.rope_index].default_fastener_kind;
        let Some(candidate) = self.catalogs.fasteners.get(self.nested_cursor) else {
            if self.fastener_matches != 1 { return Some(puzzle5d_job_fault("puzzle5d kit:in block5d fastener kind is unresolved")); }
            self.stage = Puzzle5dImportStage::BlockGripPublish;
            return None;
        };
        match block5d_fastener_chunk(reference, &candidate.id, self.fastener_offset) {
            None => self.fastener_offset += 1024,
            Some(matched) => {
                if matched {
                    self.fastener_matches += 1;
                    if self.fastener_matches > 1 { return Some(puzzle5d_job_fault("puzzle5d kit:in block5d fastener kind is ambiguous")); }
                }
                self.fastener_offset = 0;
                self.nested_cursor += 1;
            }
        }
        None
    }

    /// 🧲️ Builds the vortices of one part.
    fn turn_part_vortices(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        let vortex = self.rows("objectKinds").get(self.cursor).and_then(|row| row.get("vortices")).and_then(Value::as_array).and_then(|rows| rows.get(self.nested_cursor));
        if let Some(vortex) = vortex {
            if !puzzle5d_import_keys_are(vortex, &["id", "vortexKind", "position", "direction", "radius"]) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in vortex contains an unknown field"));
            }
            let vortex_kind = match vortex.get("vortexKind").and_then(Value::as_str) {
                Some(value) => value.to_string(),
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in vortex lacks kind")),
            };
            let point = match puzzle5d_import_vec3(vortex.get("position")) {
                Ok(value) => value,
                Err(error) => return Some(puzzle5d_job_fault(error)),
            };
            let direction = match puzzle5d_import_vec3(vortex.get("direction")) {
                Ok(value) => value,
                Err(error) => return Some(puzzle5d_job_fault(error)),
            };
            let radius = match vortex.get("radius").and_then(Value::as_f64).filter(|value| value.is_finite()) {
                Some(value) => value,
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in vortex lacks finite radius")),
            };
            let Some(part) = self.current_part.as_mut() else {
                return Some(puzzle5d_job_fault("puzzle5d kit:in lost its current part owner"));
            };
            part.grips.push(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dGripTemplate {
                id: format!("g{}", self.nested_cursor),
                name: vortex_kind.clone(),
                label: vortex_kind.clone(),
                grip_kind: Some(vortex_kind),
                point,
                direction,
                radius: Some(radius),
                ..Default::default()
            });
            self.nested_cursor += 1;
        } else {
            self.stage = Puzzle5dImportStage::PartPublish;
        }
        None
    }

    /// 🪛️ Builds the grips of the imported snapshot.
    fn turn_grips(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        if self.is_block5d() { return self.turn_block_grips(); }
        if let Some(row) = self.rows("vortexKinds").get(self.cursor) {
            if !puzzle5d_import_keys_are(row, &["id", "name", "label", "color", "defaultCableKind"]) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in vortex kind contains an unknown field"));
            }
            let id = match row.get("id").and_then(Value::as_str) {
                Some(value) => value.to_string(),
                None => return Some(puzzle5d_job_fault("puzzle5d kit:in vortex kind lacks id")),
            };
            let next = crate::standards::v1::subsets::any::schema::document_records::Puzzle5dCatalogGripKind {
                id: id.clone(),
                code: row.get("name").and_then(Value::as_str).map(str::to_string),
                label: row.get("label").and_then(Value::as_str).map(str::to_string),
                color: row.get("color").and_then(Value::as_str).unwrap_or_default().to_string(),
                default_rope_kind: row.get("defaultCableKind").and_then(Value::as_str).unwrap_or_default().to_string(),
                ..Default::default()
            };
            match self.grip_index.iter().find_map(|(candidate, index)| (candidate == &id).then_some(*index)) {
                Some(index) => self.catalogs.grips[index] = next,
                None => {
                    self.grip_index.push((id, self.catalogs.grips.len()));
                    self.catalogs.grips.push(next);
                }
            }
            self.catalog_changed = true;
            self.cursor += 1;
        } else {
            self.stage = Puzzle5dImportStage::Compatibility;
            self.cursor = 0;
        }
        None
    }

    /// 🔧️ Checks the compatibility of the imported snapshot.
    fn turn_compatibility(&mut self) -> Option<crate::puzzle_job::JobTurn> {
        if let Some(row) = self.rows("kindCompatibility").get(self.cursor) {
            if !puzzle5d_import_keys_are(row, &["source", "target", "bidirectional", "important", "specificity"]) {
                return Some(puzzle5d_job_fault("puzzle5d kit:in compatibility contains an unknown field"));
            }
            let parsed = match <crate::standards::v1::subsets::any::schema::document_records::Puzzle5dKindCompatibility as FromValue>::from_value(semio_framework_pack_json::to_dsl_value(row)) {
                Ok(parsed) => parsed,
                Err(error) => return Some(puzzle5d_job_fault(error.to_string())),
            };
            let key = (parsed.source.clone(), parsed.target.clone());
            match self.compatibility_index.iter().find_map(|(candidate, index)| (candidate == &key).then_some(*index)) {
                Some(index) if self.compatibility[index] == parsed => {}
                Some(index) => {
                    if let Err(error) = self.push_mutation(crate::standards::v1::subsets::any::schema::mutations::disconnect_kind_compatibility(parsed.source.clone(), parsed.target.clone())) {
                        return Some(puzzle5d_job_fault(error));
                    }
                    if let Err(error) = self.push_mutation(crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility(parsed.source.clone(), parsed.target.clone(), parsed.bidirectional, parsed.important, parsed.specificity, None)) {
                        return Some(puzzle5d_job_fault(error));
                    }
                    self.compatibility[index] = parsed;
                }
                None => {
                    if let Err(error) = self.push_mutation(crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility(parsed.source.clone(), parsed.target.clone(), parsed.bidirectional, parsed.important, parsed.specificity, None)) {
                        return Some(puzzle5d_job_fault(error));
                    }
                    self.compatibility_index.push((key, self.compatibility.len()));
                    self.compatibility.push(parsed);
                }
            }
            self.cursor += 1;
        } else {
            self.stage = Puzzle5dImportStage::CatalogMutation;
        }
        None
    }

    /// 🔨️ Completes the import and publishes the result.
    fn turn_complete(&mut self,request:&ArtifactReservedToolJobRequest<EditorApp<Puzzle5dPlayApp>>) -> crate::puzzle_job::JobTurn {
        if !request.raw_wire.is_empty() {
            return crate::puzzle_job::JobTurn::Yield;
        }
        if !self.completed {
            let mutations = self.rewrite_mutations.take().unwrap_or_else(|| {
                let mut mutation_pages = std::mem::take(&mut self.mutation_pages);
                let mut mutations = std::mem::take(&mut mutation_pages[0]);
                for page in mutation_pages.iter_mut().skip(1) {
                    mutations.append(page);
                }
                mutations
            });
            let completion=&request.completion;
            if let Err(rejected) = completion.complete(Ok(Emit::mutations(mutations)), EphemeralEmit::default()) {
                let message = rejected.fault.message.clone();
                self.pending_completion_rejection = Some(rejected);
                return puzzle5d_job_fault(message);
            }
            self.completed = true;
        }
        return crate::puzzle_job::JobTurn::Complete;
    }
}

impl Puzzle5dImportJob {
    /// 🧾️ Clones one existing compatibility row from a genuine captured read and retires it before advancing.
    fn step_compatibility(&mut self, request: &ArtifactReservedToolJobRequest<EditorApp<Puzzle5dPlayApp>>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
        use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedNativeIndexedFieldProjection};
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.compatibility_pending.is_some() {
            if let Some(owner) = self.compatibility_clone.as_mut() {
                if owner.terminal_is_empty() {
                    let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Puzzle5dCompatibilityClone>>(), depth: 1, ..Default::default() };
                    if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
                    self.compatibility_clone = None;
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                    return Ok(true);
                }
                let demand = owner.next_close_demands(cx.retained_grant().maximum_copy_bytes)?;
                let step = cx.with_original_retirement(|cx| semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.close_step(effect)))?;
                return Ok(step.progress() != RetainedCloneProgress::default());
            }
            if self.compatibility.len() >= self.compatibility.capacity() { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "puzzle5d compatibility reserve exhausted").into()); }
            let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Puzzle5dCompatibility>() + std::mem::size_of::<Option<Puzzle5dCompatibility>>() + std::mem::size_of::<usize>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            self.compatibility.push(self.compatibility_pending.take().expect("pending compatibility checked"));
            self.cursor += 1;
            cx.consume_fuel(1);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(true);
        }
        if let Some(owner) = self.compatibility_clone.as_mut() {
            let grant = cx.retained_grant();
            let pending = &mut self.compatibility_pending;
            let mut reported = None;
            let mut work = 0;
            let settlement = cx.with_original_source_effect(grant, |_, effect| {
                let turn = owner.advance(effect);
                work = turn.work;
                let progress = owner.step_progress();
                let result = turn.result.map(|value| {
                    if let Some(value) = value { *pending = Some(value); owner.begin_close(); }
                    RetainedCloneStep::Progress(progress)
                });
                reported = Some(RetainedWorkOutcome { result, work });
            });
            let received = reported.map(|turn| semio_framework_job::receive_original_retained_work(cx, turn));
            return match (received, settlement) {
                (Some(Err(mut failure)), Err(refusal)) => { if failure.context_refusal.is_none() { failure.context_refusal = Some(refusal); } Err(failure) }
                (Some(Err(failure)), _) => Err(failure),
                (_, Err(refusal)) => Err(refusal.into()),
                (Some(Ok(step)), Ok(Some(((), performed)))) if work == performed => Ok(step.progress() != RetainedCloneProgress::default() || self.compatibility_pending.is_some()),
                (None, Ok(None)) => Ok(false),
                _ => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "puzzle5d compatibility clone changed its original work receipt").into()),
            };
        }
        if self.cursor >= request.snapshot.typed().kind_compatibility.len() {
            if cx.fuel_remaining() == 0 { return Ok(false); }
            self.stage = Puzzle5dImportStage::IndexParts;
            self.cursor = 0;
            cx.consume_fuel(1);
            return Ok(true);
        }
        if self.compatibility_read.is_some() {
            let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<Puzzle5dCompatibilityRead>>() + 2 * std::mem::size_of::<Option<Puzzle5dCompatibilityClone>>(), depth: 1, ..Default::default() };
            const VALIDATION_WORK: u64 = 16;
            if cx.fuel_remaining() < VALIDATION_WORK || cx.original_total_fuel_remaining() < VALIDATION_WORK || !cx.retained_work_can_enter(demand) { return Ok(false); }
            cx.consume_fuel(VALIDATION_WORK);
            if !self.compatibility_read.as_ref().and_then(Puzzle5dCompatibilityRead::try_get).is_some_and(|read| std::ptr::eq(read, request.snapshot.as_ref())) {
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "puzzle5d compatibility captured root changed").into());
            }
            let read = self.compatibility_read.take().expect("captured read checked");
            let witness = unsafe { RetainedNativeIndexedFieldProjection::new(puzzle5d_compatibility_at, self.cursor, 2) };
            let failure = match Puzzle5dCompatibilityClone::new_captured_indexed(read, witness, request.canonical_base_revision) {
                Ok(owner) => { self.compatibility_clone = Some(owner); None },
                Err((error, read)) => { self.compatibility_read = Some(read); Some(error) }
            };
            let copied_bytes = if failure.is_some() { 2 * std::mem::size_of::<Option<Puzzle5dCompatibilityRead>>() } else { demand.copy_bytes };
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })?;
            if let Some(error) = failure { return Err(error.into()); }
            return Ok(true);
        }
        let demand = Puzzle5dCompatibilityRead::duplicate_original_demands();
        if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        let turn = request.snapshot_read.duplicate_original(&mut self.compatibility_read, cx.retained_grant());
        let progress = turn.result.as_ref().copied().unwrap_or_default();
        semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work })?;
        Ok(progress != RetainedCloneProgress::default())
    }

    /// 🧩️ Advances one paid comparison or row move in the exact geometry import.
    fn step_geometry_merge(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let (complete, progressed) = self.geometry_import.advance(cx)?;
        if complete {
            self.catalog_changed = self.geometry_import.has_output();
            self.stage = Puzzle5dImportStage::CatalogMutation;
        }
        Ok(complete || progressed)
    }

    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self,request:&mut ArtifactReservedToolJobRequest<EditorApp<Puzzle5dPlayApp>>,cx: &mut StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        match self.outbox.phase(cx)? {
            crate::puzzle_job::OutboxPhase::Building => return self.outbox.advance(cx).map_err(semio_framework_job::OriginalTurnFailure::from),
            crate::puzzle_job::OutboxPhase::Delivered | crate::puzzle_job::OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            crate::puzzle_job::OutboxPhase::Idle => {}
        }
        if !self.input_captured{let bytes=2*std::mem::size_of::<Option<semio_plugin::ArtifactReservedToolInput>>();let d=semio_framework_value::RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};if cx.should_yield()||!cx.retained_work_can_enter(d){return Ok(None)}self.input=request.input.take();self.input_captured=true;cx.consume_fuel(1);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;return Ok(None)}
        if self.stage == Puzzle5dImportStage::GeometryMerge && !self.closing && !cx.is_cancelled() {
            if !self.step_geometry_merge(cx)? { return Ok(None); }
            self.progress = self.progress.saturating_add(1);
            let checkpoint = self.checkpoint();
            return self.outbox.settle(checkpoint, cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.stage == Puzzle5dImportStage::LoadCompatibility {
            if !self.step_compatibility(request, cx)? { return Ok(None); }
            self.progress = self.progress.saturating_add(1);
            let checkpoint = self.checkpoint();
            return self.outbox.settle(checkpoint, cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        if self.stage==Puzzle5dImportStage::Complete&&!request.raw_wire.is_empty(){return crate::editor::puzzle5d::session::support::puzzle5d_prepare_original_wire(&mut request.raw_wire,&mut self.outbox,cx)}
        let turn = if cx.fuel_exhausted() || cx.deadline_exceeded() { crate::puzzle_job::JobTurn::Yield } else { self.turn(request,cx) };
        self.outbox.settle(turn, cx).map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

impl semio_plugin::plugin_app_close_prelude::ArtifactReservedWork<EditorApp<Puzzle5dPlayApp>> for Puzzle5dImportJob {
    fn step<'a>(&'a mut self,request:&'a mut ArtifactReservedToolJobRequest<EditorApp<Puzzle5dPlayApp>>,cx:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(request,cx))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a semio_framework_job::JobOutcomeDescriptor) -> Result<semio_framework_job::JobOutcomeView<'a>, semio_framework_value::ValueError> {
        self.outbox.borrow_outcome(descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(owner) = self.compatibility_clone.as_mut() { owner.begin_close(); }
        if let Some(execution) = self.rewrite_execution.as_mut() {
            execution.begin_close();
        }
    }
    fn close_demands(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{
        if let Some(owner) = self.compatibility_clone.as_ref() {
            return if owner.terminal_is_empty() { Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Puzzle5dCompatibilityClone>>(), depth: 1, ..Default::default() }) } else { owner.next_close_demands(body) };
        }
        if let Some(execution) = self.rewrite_execution.as_ref().filter(|execution| !execution.terminal_is_empty()) {
            return execution.close_demands(body);
        }
        if !self.close_staged{return Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Puzzle5dImportOwners>(),depth:1,..Default::default()})}crate::puzzle_job::job_close_demands(&self.outbox,&self.owners,body)
    }
    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        self.begin_close();
        if let Some(owner) = self.compatibility_clone.as_mut() {
            if owner.terminal_is_empty() {
                let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Puzzle5dCompatibilityClone>>(), depth: 1, ..Default::default() };
                return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                    self.compatibility_clone = None;
                    semio_framework_value::RetainedWorkOutcome::<_, semio_framework_value::ValueError> { result: Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
                });
            }
            let demand = owner.next_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            let step = semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.close_step(effect))?;
            return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        if let Some(execution) = self.rewrite_execution.as_mut().filter(|execution| !execution.terminal_is_empty()) {
            let demand = execution.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| execution.close_step(effect))?;
            return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        self.closing=true;if !self.close_staged{let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;return semio_framework_job::close_original_retained_step(cx,demand,|_|{self.owners.stage(Puzzle5dImportOwners{input:self.input.take(),media_json:self.media_json.take(),geometry_import:std::mem::take(&mut self.geometry_import),fragment:self.fragment.take(),catalogs:std::mem::take(&mut self.catalogs),compatibility:std::mem::take(&mut self.compatibility),compatibility_read:self.compatibility_read.take(),compatibility_pending:self.compatibility_pending.take(),part_index:std::mem::take(&mut self.part_index),grip_index:std::mem::take(&mut self.grip_index),compatibility_index:std::mem::take(&mut self.compatibility_index),mutation_pages:std::mem::take(&mut self.mutation_pages),rewrite_mutations:self.rewrite_mutations.take(),current_part:self.current_part.take(),pending_completion_rejection:self.pending_completion_rejection.take()});self.close_staged=true;semio_framework_value::RetainedWorkOutcome::<_,semio_framework_value::ValueError>{result:Ok(semio_framework_value::RetainedCloneStep::Progress(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}})}crate::puzzle_job::job_close_step(&mut self.outbox,&mut self.owners,cx)
    }
    fn terminal_is_empty(&self)->bool{
        self.closing&&self.close_staged&&self.outbox.terminal_is_empty()&&self.owners.is_empty()&&self.compatibility_clone.is_none()
            && self.rewrite_execution.as_ref().is_none_or(QueryExecution::terminal_is_empty)
    }
}
//#endregion 🧵️ReservedJobs
