//! 📥️ Import snapshot work: the picked file decoded in bounded funded turns — parse, head, row conversion, pack encode and load — so no turn runs the whole file, and a cancelled import never reaches the document.

use crate::editor::puzzle5d::commands::import_snapshot::{puzzle5d_dsl_is_document, puzzle5d_import_source, puzzle5d_load_document_effect_from_pack, Puzzle5dImportFault, Puzzle5dImportSource};
use crate::editor::puzzle5d::entities::{puzzle5d_snapshot_head_from_document, schema_fastener_of, schema_part_of, schema_target_volume_of, Puzzle5dDocument, Puzzle5dFastener, Puzzle5dPart, Puzzle5dSnapshot, Puzzle5dTargetVolume};
use crate::editor::puzzle5d::interaction::{puzzle5d_notice_emit, Puzzle5dCommand, Puzzle5dEditor};
use crate::retained_command::{PuzzleJsonParse, PuzzleJsonParseTurn};
use crate::standards::v1::subsets::any::schema::mutations::Puzzle5dMutation;
use crate::editor::puzzle5d::config::Puzzle5dConfigMutation;
use crate::standards::v1::subsets::any::schema::play_snapshot::Puzzle5dPlaySnapshot;
use semio_framework_job::StepContext;
use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::io::binary::snapshot::{pack_work, Puzzle5dPackRows, Puzzle5dPackTable};
use semio_framework_value::{DslValue, FromValue};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{EditorApp, Emit, Fault};

/// 🧭️ The import's stages, each advanced in bounded steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle5dImportStage {
    Parse,
    Head,
    Rows,
    Pack,
    Load,
    Complete,
    Closing,
}

/// 🧮️ Items one turn's grant funds: the grammar units one parse turn spends and the rows one conversion turn turns into snapshot rows, so a turn consumes exactly what the host granted and yields on its deadline.
fn puzzle5d_import_turn_items(cx: &StepContext<'_>) -> usize {
    cx.retained_grant().maximum_items.max(1)
}

const PUZZLE5D_IMPORT_ROW_KINDS: usize = 3;

/// ♻️ The owners one `Puzzle5dImportSnapshotWork` still holds when its job closes, retired as one controlled bundle.
#[derive(Default, semio_framework_value::RetireOwned)]
struct Puzzle5dImportOwners {
    parse: PuzzleJsonParse,
    root: Option<DslValue>,
    parts: Vec<DslValue>,
    fasteners: Vec<DslValue>,
    target_volumes: Vec<DslValue>,
    snapshot: Option<Puzzle5dSnapshot>,
    pack: Option<Vec<u8>>,
}

/// 📥️ Decodes one imported file into the whole-document load across many funded turns. Cancellation retires the partial decode and publishes nothing.
pub struct Puzzle5dImportSnapshotWork {
    stage: Puzzle5dImportStage,
    kind: usize,
    cursor: usize,
    owners: Puzzle5dImportOwners,
    rows_packed: Puzzle5dPackRows,
    packing: Option<semio_os_kernel::ResumableSnapshotPack>,
    close_owners: crate::puzzle_job::WorkClosing<Puzzle5dImportOwners>,
}

impl Default for Puzzle5dImportSnapshotWork {
    fn default() -> Self {
        Self { stage: Puzzle5dImportStage::Parse, kind: 0, cursor: 0, owners: Puzzle5dImportOwners::default(), rows_packed: Default::default(), packing: None, close_owners: Default::default() }
    }
}

impl Puzzle5dImportSnapshotWork {
    fn rows(&mut self) -> &mut Vec<DslValue> {
        match self.kind {
            0 => &mut self.owners.parts,
            1 => &mut self.owners.fasteners,
            _ => &mut self.owners.target_volumes,
        }
    }

    fn take_row_tables(&mut self) {
        let Some(DslValue::Object(entries)) = self.owners.root.as_mut() else { return };
        for (key, table) in [("parts", &mut self.owners.parts), ("fasteners", &mut self.owners.fasteners), ("targetVolumes", &mut self.owners.target_volumes)] {
            if let Some((_, DslValue::Array(rows))) = entries.iter_mut().find(|(name, _)| name == key) {
                *table = std::mem::take(rows);
            }
        }
    }

    fn convert_row(&mut self, row: DslValue) -> Result<(), semio_framework_value::ValueError> {
        let kind = self.kind;
        if self.owners.snapshot.is_none() {
            return Err(semio_framework_value::ValueError::invariant("puzzle5d import converts rows before its head"));
        }
        let rows = &mut self.rows_packed;
        match kind {
            0 => rows.push(Puzzle5dPackTable::Parts, &schema_part_of(&Puzzle5dPart::from_value(row)?)?),
            1 => rows.push(Puzzle5dPackTable::Fasteners, &schema_fastener_of(&Puzzle5dFastener::from_value(row)?)),
            _ => rows.push(Puzzle5dPackTable::TargetVolumes, &schema_target_volume_of(&Puzzle5dTargetVolume::from_value(row)?)?),
        }
        Ok(())
    }

    fn refuse(&mut self, fault: Puzzle5dImportFault, view_state: Option<&semio_plugin::ViewModel>) -> Emit<Puzzle5dMutation, Puzzle5dConfigMutation> {
        self.stage = Puzzle5dImportStage::Complete;
        match fault {
            Puzzle5dImportFault::Capacity => puzzle5d_notice_emit(view_state, |labels| labels.import_too_large.as_str()),
            Puzzle5dImportFault::Payload => puzzle5d_notice_emit(view_state, |labels| labels.import_invalid.as_str()),
        }
    }
}

impl<A: Puzzle5dEditor> ArtifactCommandWork<EditorApp<A>> for Puzzle5dImportSnapshotWork {
    fn tool_id(&self) -> &'static str {
        "importSnapshot"
    }

    fn extent(&self, _command: &Puzzle5dCommand, _snapshot: &Puzzle5dPlaySnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<A>>>) -> Option<usize> {
        Some(1)
    }

    fn work_demands(&self, _input: &ArtifactCommandInputs<'_, EditorApp<A>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        crate::retained_command::step_demands::<EditorApp<A>>(size_of::<Self>())
    }

    fn reports_progress(&self) -> bool {
        self.stage != Puzzle5dImportStage::Parse
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<A>>, semio_framework_job::OriginalTurnFailure> {
        let view_state = input.context.and_then(|context| context.view_state.as_deref());
        match self.stage {
            Puzzle5dImportStage::Parse => {
                let turn = match puzzle5d_import_source(input.command.args()) {
                    Err(fault) => return Ok(ArtifactCommandWorkStep::Complete(self.refuse(fault, view_state))),
                    Ok(Puzzle5dImportSource::Inline(payload)) => PuzzleJsonParseTurn::Complete(semio_framework_pack_json::to_dsl_value(payload)),
                    Ok(Puzzle5dImportSource::Text(text)) => self.owners.parse.advance(text, puzzle5d_import_turn_items(cx) as u64, cx)?,
                };
                match turn {
                    PuzzleJsonParseTurn::Pending => {}
                    PuzzleJsonParseTurn::Refused => return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle5dImportFault::Payload, view_state))),
                    PuzzleJsonParseTurn::Complete(root) => {
                        self.owners.root = Some(root);
                        self.stage = Puzzle5dImportStage::Head;
                    }
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-import-parse", "Reading the file", "Datei wird gelesen"))
            }
            Puzzle5dImportStage::Head => {
                if !self.owners.root.as_ref().is_some_and(puzzle5d_dsl_is_document) {
                    return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle5dImportFault::Payload, view_state)));
                }
                self.take_row_tables();
                let root = self.owners.root.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle5d import lost its parsed root"))?;
                let head = Puzzle5dDocument::from_value(root).ok().and_then(|head| puzzle5d_snapshot_head_from_document(&head).ok());
                let Some(snapshot) = head else {
                    return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle5dImportFault::Payload, view_state)));
                };
                self.owners.snapshot = Some(snapshot);
                self.stage = Puzzle5dImportStage::Rows;
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-import-head", "Reading the document header", "Dokumentkopf wird gelesen"))
            }
            Puzzle5dImportStage::Rows => {
                let (mut converted, chunk) = (0, puzzle5d_import_turn_items(cx));
                while self.kind < PUZZLE5D_IMPORT_ROW_KINDS && converted < chunk && (converted == 0 || !cx.should_yield()) {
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
                        return Ok(ArtifactCommandWorkStep::Complete(self.refuse(Puzzle5dImportFault::Payload, view_state)));
                    }
                }
                cx.consume_fuel(converted as u64);
                if self.kind >= PUZZLE5D_IMPORT_ROW_KINDS {
                    self.stage = Puzzle5dImportStage::Pack;
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-import-rows", "Converting the parts", "Teile werden umgewandelt"))
            }
            Puzzle5dImportStage::Pack => {
                if self.packing.is_none() {
                    let head = self.owners.snapshot.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle5d import packs before its rows"))?;
                    self.packing = Some(pack_work(&head, std::mem::take(&mut self.rows_packed))?);
                }
                let units = puzzle5d_import_turn_items(cx);
                let packing = self.packing.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle5d import lost its pack work"))?;
                if let Some(pack) = packing.step(units, &mut || !cx.should_yield())? {
                    self.owners.pack = Some(pack);
                    self.packing = None;
                    self.stage = Puzzle5dImportStage::Load;
                }
                Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-import-pack", "Packing the document", "Dokument wird gepackt"))
            }
            Puzzle5dImportStage::Load => {
                let pack = self.owners.pack.take().ok_or_else(|| semio_framework_value::ValueError::invariant("puzzle5d import loads before its pack"))?;
                self.stage = Puzzle5dImportStage::Complete;
                Ok(ArtifactCommandWorkStep::Complete(Emit { effects: vec![puzzle5d_load_document_effect_from_pack(pack)], ..Default::default() }))
            }
            Puzzle5dImportStage::Complete => Err(Fault::from("puzzle5d-import-work-repeated").into()),
            Puzzle5dImportStage::Closing => Err(Fault::from("puzzle5d-import-work-closing").into()),
        }
    }

    fn begin_close(&mut self) {
        self.stage = Puzzle5dImportStage::Closing;
        self.close_owners.stage(std::mem::take(&mut self.owners));
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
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
        self.stage == Puzzle5dImportStage::Closing && self.close_owners.is_empty()
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }
}
