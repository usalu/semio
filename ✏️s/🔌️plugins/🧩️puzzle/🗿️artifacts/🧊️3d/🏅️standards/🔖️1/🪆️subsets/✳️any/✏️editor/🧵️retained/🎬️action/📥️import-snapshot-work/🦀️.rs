//! 📥️ Import snapshot work: the picked file decoded in bounded funded turns — parse, head, row conversion, pack encode and load — so no turn runs the whole file, and a cancelled import never reaches the document.

use super::*;
use semio_framework_value::DslValue;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_s_artifact_puzzle_3d_commands_document::import_snapshot::{puzzle3d_import_schema_admitted, puzzle3d_import_source, puzzle3d_load_document_effect_from_pack, Puzzle3dImportFault, Puzzle3dImportSource};
use semio_s_artifact_puzzle_3d_editor_snapshot::{puzzle3d_attraction_from_host_snapshot, puzzle3d_object_from_host_snapshot, puzzle3d_reference_from_host_snapshot, puzzle3d_snapshot_head_from_host_snapshot, puzzle3d_target_volume_from_host_snapshot, Puzzle3dAttraction, Puzzle3dReference, Puzzle3dSceneSnapshot, Puzzle3dTargetVolume};
use semio_s_artifact_puzzle_3d_model::io::binary::snapshot::{pack_work, Puzzle3dPackRows, Puzzle3dPackTable};
use semio_s_plugin_puzzle_retained::{PuzzleJsonParse, PuzzleJsonParseTurn};

/// 🧭️ The import's stages, each advanced in bounded steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle3dImportStage {
    Parse,
    Head,
    Rows,
    Pack,
    Load,
    Complete,
    Closing,
}

/// 🧮️ Grammar units one parse turn may spend.
pub const PUZZLE3D_IMPORT_PARSE_UNITS: u64 = 256;

/// 🧮️ Rows one conversion step may turn into document rows.
pub const PUZZLE3D_IMPORT_ROW_CHUNK: usize = 4;

const PUZZLE3D_IMPORT_ROW_KINDS: usize = 4;

/// ♻️ The owners one `Puzzle3dImportSnapshotWork` still holds when its job closes, retired as one controlled bundle.
#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct Puzzle3dImportOwners {
    parse: PuzzleJsonParse,
    root: Option<DslValue>,
    objects: Vec<DslValue>,
    attractions: Vec<DslValue>,
    target_volumes: Vec<DslValue>,
    references: Vec<DslValue>,
    document: Option<Puzzle3dSnapshot>,
    pack: Option<Vec<u8>>,
}

/// 📥️ Decodes one imported file into the whole-document load across many funded turns. Cancellation retires the partial decode and publishes nothing.
pub struct Puzzle3dImportSnapshotWork {
    stage: Puzzle3dImportStage,
    kind: usize,
    cursor: usize,
    owners: Puzzle3dImportOwners,
    rows_packed: Puzzle3dPackRows,
    packing: Option<store::ResumableSnapshotPack>,
    close_owners: semio_s_plugin_puzzle_jobs::WorkClosing<Puzzle3dImportOwners>,
}

impl Default for Puzzle3dImportSnapshotWork {
    fn default() -> Self {
        Self { stage: Puzzle3dImportStage::Parse, kind: 0, cursor: 0, owners: Puzzle3dImportOwners::default(), rows_packed: Default::default(), packing: None, close_owners: Default::default() }
    }
}

impl Puzzle3dImportSnapshotWork {
    fn rows(&mut self) -> &mut Vec<DslValue> {
        match self.kind {
            0 => &mut self.owners.objects,
            1 => &mut self.owners.attractions,
            2 => &mut self.owners.target_volumes,
            _ => &mut self.owners.references,
        }
    }

    fn take_row_tables(&mut self) {
        let Some(DslValue::Object(entries)) = self.owners.root.as_mut() else { return };
        for (key, table) in [("objects", &mut self.owners.objects), ("attractions", &mut self.owners.attractions), ("targetVolumes", &mut self.owners.target_volumes), ("references", &mut self.owners.references)] {
            if let Some((_, DslValue::Array(rows))) = entries.iter_mut().find(|(name, _)| name == key) {
                *table = std::mem::take(rows);
            }
        }
    }

    fn convert_row(&mut self, row: DslValue) -> Result<(), semio_framework_value::ValueError> {
        let kind = self.kind;
        if self.owners.document.is_none() {
            return Err(semio_framework_value::ValueError::invariant("puzzle3d import converts rows before its head"));
        }
        let rows = &mut self.rows_packed;
        match kind {
            0 => rows.push(Puzzle3dPackTable::Objects, &puzzle3d_object_from_host_snapshot(&Puzzle3dObject::from_value(row)?)?),
            1 => rows.push(Puzzle3dPackTable::Attractions, &puzzle3d_attraction_from_host_snapshot(&Puzzle3dAttraction::from_value(row)?)),
            2 => rows.push(Puzzle3dPackTable::TargetVolumes, &puzzle3d_target_volume_from_host_snapshot(&Puzzle3dTargetVolume::from_value(row)?)?),
            _ => rows.push(Puzzle3dPackTable::References, &puzzle3d_reference_from_host_snapshot(&Puzzle3dReference::from_value(row)?)),
        }
        Ok(())
    }

    fn refuse(&mut self, fault: Puzzle3dImportFault, view_state: Option<&semio_plugin::ViewModel>) -> Emit<Puzzle3dMutation, Puzzle3dConfigMutation> {
        self.stage = Puzzle3dImportStage::Complete;
        match fault {
            Puzzle3dImportFault::Capacity => puzzle3d_notice_emit(view_state, |labels| labels.import_too_large.as_str()),
            Puzzle3dImportFault::Payload => puzzle3d_notice_emit(view_state, |labels| labels.import_invalid.as_str()),
        }
    }
}

impl<A: Puzzle3dEditor> ArtifactCommandWork<EditorApp<A>> for Puzzle3dImportSnapshotWork {
    fn tool_id(&self) -> &'static str {
        "importSnapshot"
    }

    fn extent(&self, _command: &Puzzle3dCommand, _snapshot: &Puzzle3dPlaySnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<A>>>) -> Option<usize> {
        Some(1)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<A>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_s_plugin_puzzle_retained::step_demands::<EditorApp<A>>(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        self.stage != Puzzle3dImportStage::Parse
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, semio_framework_job::OriginalTurnFailure> {
        let _timed = semio_s_plugin_puzzle_jobs::close_census::ImportStepGuard::begin(self.stage as u8);
        let view_state = input.context.and_then(|context| context.view_state.as_deref());
        match self.stage {
            Puzzle3dImportStage::Parse => {
                let turn = match puzzle3d_import_source(input.command.args()) {
                    Err(fault) => return Ok(ArtifactCommandWorkStep::Complete(self.refuse(fault, view_state))),
                    Ok(Puzzle3dImportSource::Inline(payload)) => PuzzleJsonParseTurn::Complete(semio_framework_pack_json::to_dsl_value(payload)),
                    Ok(Puzzle3dImportSource::Text(text)) => self.owners.parse.advance(text, PUZZLE3D_IMPORT_PARSE_UNITS, cx)?,
                };
                match turn {
                    PuzzleJsonParseTurn::Pending => {}
                    PuzzleJsonParseTurn::Refused => return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle3dImportFault::Payload, view_state))),
                    PuzzleJsonParseTurn::Complete(root) => {
                        self.owners.root = Some(root);
                        self.stage = Puzzle3dImportStage::Head;
                    }
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle3d-import-parse", "Reading the file", "Datei wird gelesen"))
            }
            Puzzle3dImportStage::Head => {
                let schema = match self.owners.root.as_ref() {
                    Some(DslValue::Object(entries)) => entries.iter().find(|(name, _)| name == "schema").and_then(|(_, value)| if let DslValue::String(text) = value { Some(text.as_str()) } else { None }),
                    _ => None,
                };
                if !puzzle3d_import_schema_admitted(schema) {
                    return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle3dImportFault::Payload, view_state)));
                }
                self.take_row_tables();
                let root = self.owners.root.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle3d import lost its parsed root"))?;
                let head = Puzzle3dSceneSnapshot::from_value(root).ok().and_then(|head| puzzle3d_snapshot_head_from_host_snapshot(&head).ok());
                let Some(document) = head else {
                    return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle3dImportFault::Payload, view_state)));
                };
                self.owners.document = Some(document);
                self.stage = Puzzle3dImportStage::Rows;
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle3d-import-head", "Reading the document header", "Dokumentkopf wird gelesen"))
            }
            Puzzle3dImportStage::Rows => {
                let mut converted = 0;
                while self.kind < PUZZLE3D_IMPORT_ROW_KINDS && converted < PUZZLE3D_IMPORT_ROW_CHUNK && (converted == 0 || !cx.should_yield()) {
                    let cursor = self.cursor;
                    let rows = self.rows();
                    if cursor >= rows.len() {
                        self.kind += 1;
                        self.cursor = 0;
                        continue;
                    }
                    let row = std::mem::replace(&mut rows[cursor], DslValue::Null);
                    self.cursor += 1;
                    converted += 1;
                    if self.convert_row(row).is_err() {
                        return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle3dImportFault::Payload, view_state)));
                    }
                }
                cx.consume_fuel(converted as u64);
                if self.kind >= PUZZLE3D_IMPORT_ROW_KINDS {
                    self.stage = Puzzle3dImportStage::Pack;
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle3d-import-rows", "Converting the objects", "Objekte werden umgewandelt"))
            }
            Puzzle3dImportStage::Pack => {
                if self.packing.is_none() {
                    let head = self.owners.document.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle3d import packs before its rows"))?;
                    semio_s_plugin_puzzle_jobs::close_census::import_fact(0, self.rows_packed.len(Puzzle3dPackTable::Objects) as u32);
                    semio_s_plugin_puzzle_jobs::close_census::import_fact(1, self.rows_packed.len(Puzzle3dPackTable::Attractions) as u32);
                    semio_s_plugin_puzzle_jobs::close_census::import_fact(2, self.rows_packed.len(Puzzle3dPackTable::TargetVolumes) as u32);
                    semio_s_plugin_puzzle_jobs::close_census::import_fact(3, self.rows_packed.len(Puzzle3dPackTable::References) as u32);
                    semio_s_plugin_puzzle_jobs::close_census::import_fact(4, cx.retained_grant().maximum_items as u32);
                    self.packing = Some(pack_work(&head, std::mem::take(&mut self.rows_packed))?);
                }
                let units = cx.retained_grant().maximum_items.max(1);
                let packing = self.packing.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle3d import lost its pack work"))?;
                if let Some(pack) = packing.step(units, &mut || !cx.should_yield())? {
                    self.owners.pack = Some(pack);
                    self.packing = None;
                    self.stage = Puzzle3dImportStage::Load;
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle3d-import-pack", "Packing the document", "Dokument wird gepackt"))
            }
            Puzzle3dImportStage::Load => {
                let pack = self.owners.pack.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle3d import loads before its pack"))?;
                self.stage = Puzzle3dImportStage::Complete;
                Ok(ArtifactCommandWorkStep::Complete(Emit { effects: vec![puzzle3d_load_document_effect_from_pack(pack)], ui_scope: puzzle3d_scope(puzzle3d_command_scope_class("importSnapshot")), ..Default::default() }))
            }
            Puzzle3dImportStage::Complete => Err(Fault::from("puzzle3d-import-work-repeated").into()),
            Puzzle3dImportStage::Closing => Err(Fault::from("puzzle3d-import-work-closing").into()),
        }
    }

    fn begin_close(&mut self) {
        self.stage = Puzzle3dImportStage::Closing;
        self.close_owners.stage(std::mem::take(&mut self.owners));
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        semio_framework_job::close_original_nested_step(cx, |cx, _grant| self.close_owners.close_batch(cx))
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_owners.demands(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_owners.demands(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_owners.demands(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_owners.demands(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.stage == Puzzle3dImportStage::Closing && self.close_owners.is_empty()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
}

