//! 🫙️ Stores the document's images as content tiles and loads them back through the retained blob port: `storeImageTiles`
//! writes every blob of every image, `loadImageTiles` walks each image tree from its root and checks every blob against the
//! document's pixels. Computing, the host round trips, progress and cancel stay one job.

extern crate semio_os_kernel as protocol;

#[path = "🏭️factory/🦀️.rs"]
mod factory;
#[path = "⚙️job/🦀️.rs"]
mod job;
#[path = "🔔️trigger/🦀️.rs"]
mod trigger;

pub use factory::{raster_image_tiles_contract, RasterImageTilesJobFactory, RASTER_IMAGE_TILES_RAW_BYTES, RASTER_IMAGE_TILES_TOOL_IDS};
pub use job::{ImageTileJob, TileDirection, TileImage, TileStep};
pub use trigger::{load_effect, retry_load, LOAD_IMAGE_TILES_ACTION};

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::Emit;
use semio_s_artifact_raster_raster_editor_commands::commands::work_app::RasterWorkApp;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

const STORE: &[u8] = r#"{"en":"Storing image tiles","de":"Bildkacheln werden gespeichert"}"#.as_bytes();
const LOAD: &[u8] = r#"{"en":"Loading image tiles","de":"Bildkacheln werden geladen"}"#.as_bytes();
const CLOSE_BODY_BYTES: usize = 65_536;

/// 🧵️ `LOAD` picks the direction: `false` is `storeImageTiles`, `true` is `loadImageTiles`.
#[derive(Default)]
pub struct ImageTilesWork<const LOAD_TILES: bool> {
    job: Option<ImageTileJob>,
    instance: u32,
}

fn images(snapshot: &RasterSnapshot) -> Vec<TileImage> {
    snapshot
        .assets
        .keys()
        .filter_map(|asset| semio_s_artifact_raster_raster_model::raster_image(&snapshot.assets, asset))
        .filter_map(|mut image| {
            let frame = (!image.frames.is_empty()).then(|| image.frames.swap_remove(0))?;
            Some(TileImage { width: image.width, height: image.height, rgba: frame.rgba8 })
        })
        .collect()
}

fn notice(load: bool, blobs: usize, german: bool) -> String {
    match (load, german) {
        (false, false) => format!("Stored {blobs} image tile blobs."),
        (false, true) => format!("{blobs} Kachelblöcke des Bildes gespeichert."),
        (true, false) => format!("Loaded {blobs} image tile blobs."),
        (true, true) => format!("{blobs} Kachelblöcke des Bildes geladen."),
    }
}

impl<A: RasterWorkApp, const LOAD_TILES: bool> ArtifactCommandWork<A> for ImageTilesWork<LOAD_TILES> {
    fn tool_id(&self) -> &'static str {
        if LOAD_TILES {
            LOAD_IMAGE_TILES_ACTION
        } else {
            "storeImageTiles"
        }
    }

    fn extent(&self, command: &RasterCommand, _snapshot: &RasterSnapshot, _interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        matches!(command, RasterCommand::StoreImageTiles(_) | RasterCommand::LoadImageTiles(_)).then_some(1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "raster image tile work is closing").into());
        }
        if cx.should_yield() || cx.retained_grant().maximum_items == 0 || cx.retained_grant().maximum_depth == 0 {
            return Ok(ArtifactCommandWorkStep::Pending { stage: "tiles-grant", preview: b"" });
        }
        let (stage, preview) = if LOAD_TILES { ("tiles-load", LOAD) } else { ("tiles-store", STORE) };
        let Some(job) = self.job.as_mut() else {
            self.instance = input.operation.app_instance_id;
            self.job = Some(ImageTileJob::new(if LOAD_TILES { TileDirection::Load } else { TileDirection::Store }, images(input.snapshot)));
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(ArtifactCommandWorkStep::Progress { stage, preview });
        };
        let host = semio_plugin::reactor::host_for_instance(self.instance);
        Ok(match job.step(&host, cx)? {
            TileStep::Waiting => ArtifactCommandWorkStep::Pending { stage, preview: b"" },
            TileStep::Advanced => ArtifactCommandWorkStep::Progress { stage, preview },
            TileStep::Done(blobs) => {
                let german = input.context.and_then(|context| context.view_state.as_deref()).is_some_and(|view| view.locale.as_str() == "de");
                let mut emit = Emit::default();
                emit.effects.push(semio_plugin::Effect::Notify { message: notice(LOAD_TILES, blobs, german) });
                ArtifactCommandWorkStep::Complete(emit)
            }
        })
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if let Some(job) = self.job.as_mut() {
            let host = semio_plugin::reactor::host_for_instance(self.instance);
            if !job.close(&host, cx)? {
                return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
            }
            self.job = None;
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.job.as_ref().map_or(Ok(0), |job| Ok(job.close_demand(CLOSE_BODY_BYTES)?.copy_bytes))
    }
    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        self.job.as_ref().map_or(Ok(0), |job| Ok(job.close_demand(maximum_copy_bytes)?.capacity_bytes))
    }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.job.as_ref().map_or(Ok(0), |job| Ok(job.close_demand(CLOSE_BODY_BYTES)?.release_bytes))
    }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        self.job.as_ref().map_or(Ok(0), |job| Ok(job.close_demand(CLOSE_BODY_BYTES)?.depth.max(1)))
    }
    fn terminal_is_empty(&self) -> bool {
        self.job.is_none()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
