//! 🧵️ Restock as a resumable retained job: one checkpoint and one progress report per installed module, cancellable between any two of them.

use crate::editor::sourcing::commands::stock_from_catalogue::StockRun;
use crate::CurationSnapshot;
use crate::editor::sourcing::editor_vocabulary::reset_document_effect;
use crate::editor::sourcing::{SourcingCurationApp, SourcingCurationCommand, sourcing_curation_finish_emit};
use semio_framework::ToolExecutionContract;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{EditorApp, Emit, Fault};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::__value::{ValueError, ValueRefusalKind};

type App = EditorApp<SourcingCurationApp>;

pub const STOCK_FROM_CATALOGUE_TOOL_IDS: &[&str] = &["stockFromCatalogue"];
pub const STOCK_FROM_CATALOGUE_WORK_ITEMS: usize = 1;
pub const STOCK_CHECKPOINT_BYTES: usize = 8;
const CHECKPOINT_MAGIC: [u8; 4] = *b"SRS1";
const READ_STAGE: &str = "stock-read";
const MODULE_STAGE: &str = "stock-module";
const REPLAY_STAGE: &str = "stock-replay";
const READ_LABEL: &[u8] = br#"{"en":"Reading catalogue","de":"Katalog wird gelesen"}"#;
const MODULE_LABEL: &[u8] = b"{\"en\":\"Restocking from module\",\"de\":\"Bestand aus Modul wird erg\xC3\xA4nzt\"}";
const REPLAY_LABEL: &[u8] = b"{\"en\":\"Restoring restock\",\"de\":\"Bestandserg\xC3\xA4nzung wird wiederhergestellt\"}";

/// 🧾️ The execution contract of the resumable restock: one work unit and one checkpoint per step.
pub const fn stock_from_catalogue_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(crate::editor::sourcing::SOURCING_CURATION_RETAINED_RAW_BYTES, 64, 1, 16_384, 7_500, 1, 1)
}

/// 🧺️ Restock job state. Steps: read the catalogue, merge module 1..=n, publish. `steps` counts the reported ones and is the whole checkpoint.
pub struct StockFromCatalogueWork {
    run: Option<StockRun>,
    steps: u32,
    replay_target: Option<u32>,
    closing: bool,
}

impl Default for StockFromCatalogueWork {
    fn default() -> Self {
        Self::new()
    }
}

impl StockFromCatalogueWork {
    pub fn new() -> Self {
        Self { run: None, steps: 0, replay_target: None, closing: false }
    }

    pub fn steps(&self) -> u32 {
        self.steps
    }

    pub fn done(&self) -> usize {
        self.run.as_ref().map_or(0, StockRun::done)
    }

    pub fn total(&self) -> usize {
        self.run.as_ref().map_or(0, StockRun::total)
    }

    /// 🔁️ Runs one step against `snapshot` and `contributions_json`: `Ok(None)` after a progress step, `Ok(Some(document))` once the restock is complete.
    pub fn advance(&mut self, snapshot: &CurationSnapshot, contributions_json: &str) -> Option<CurationSnapshot> {
        self.steps = self.steps.saturating_add(1);
        match self.run.as_mut() {
            None => {
                self.run = Some(StockRun::begin(snapshot, contributions_json));
                None
            }
            Some(run) if !run.is_exhausted() => {
                run.advance();
                None
            }
            Some(_) => self.run.take().map(|run| run.finish(snapshot)),
        }
    }

    fn replaying(&mut self) -> bool {
        match self.replay_target {
            Some(target) if self.steps <= target => {
                if self.steps == target {
                    self.replay_target = None;
                }
                true
            }
            _ => {
                self.replay_target = None;
                false
            }
        }
    }
}

impl ArtifactCommandWork<App> for StockFromCatalogueWork {
    fn tool_id(&self) -> &'static str {
        "stockFromCatalogue"
    }

    fn extent(&self, command: &SourcingCurationCommand, _snapshot: &CurationSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        matches!(command, SourcingCurationCommand::StockFromCatalogue(_)).then_some(STOCK_FROM_CATALOGUE_WORK_ITEMS)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "restock is cancelled").into());
        }
        let first = self.run.is_none();
        let Some(document) = self.advance(input.snapshot, &input.config.contributions_json) else {
            return Ok(if self.replaying() {
                ArtifactCommandWorkStep::Replay { stage: REPLAY_STAGE, preview: REPLAY_LABEL }
            } else if first {
                ArtifactCommandWorkStep::Progress { stage: READ_STAGE, preview: READ_LABEL }
            } else {
                ArtifactCommandWorkStep::Progress { stage: MODULE_STAGE, preview: MODULE_LABEL }
            });
        };
        let emit = Emit { effects: vec![reset_document_effect(&document)], ..Default::default() };
        let window = input.context.and_then(|context| context.window_config.as_ref());
        let view = input.context.and_then(|context| context.view_state.as_deref());
        sourcing_curation_finish_emit(input.command, emit, window, view).map(ArtifactCommandWorkStep::Complete).map_err(OriginalTurnFailure::from)
    }

    fn checkpoint_byte(&self, index: usize) -> Option<u8> {
        match index {
            0..=3 => Some(CHECKPOINT_MAGIC[index]),
            4..=7 => Some(self.steps.to_le_bytes()[index - 4]),
            _ => None,
        }
    }

    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> {
        let [m0, m1, m2, m3, s0, s1, s2, s3] = checkpoint else { return Err(Fault::from("stock-checkpoint-length")) };
        if [*m0, *m1, *m2, *m3] != CHECKPOINT_MAGIC || self.run.is_some() || self.steps != 0 {
            return Err(Fault::from("stock-checkpoint-invalid"));
        }
        let steps = u32::from_le_bytes([*s0, *s1, *s2, *s3]);
        if steps > crate::standards::v1::subsets::any::schema::domain::SOURCING_MAXIMUM_MODULES as u32 + 2 {
            return Err(Fault::from("stock-checkpoint-progress"));
        }
        self.replay_target = (steps != 0).then_some(steps);
        Ok(())
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn terminal_is_empty(&self) -> bool {
        true
    }
}
