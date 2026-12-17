"""🔒 Stage presenter commit authority and preserve irreversible surface completion."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
wgpu = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu')
renderer = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer')
draw = wgpu / '🖍️draw/🎮️execution'
paths = {
    'gate': wgpu / '🎟️prepared/🛡️presentation-gate/🦀️.rs',
    'raster': renderer / '🎨️presentation-raster/🦀️.rs',
    'presenter': renderer / '🖥️frame-presentation/🎬️present-step-inner/🦀️.rs',
    'cursor': draw / '🎚️present-cursor-and-helpers/🦀️.rs',
    'gpu': draw / '🧷️prepared-upload-and-present-steps/🦀️.rs',
    'draw': draw / '🦀️.rs',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {key: path.read_bytes() for key, path in paths.items()}
sources = {key: data.decode() for key, data in raw.items()}
with ZipFile(ticket / '🗑️generated' / 'wgpu-group-renderer-composed-dec13.zip') as archive:
    guards = json.loads(archive.read('stage.json'))['bases']
    for key in ('cursor', 'gpu', 'draw'):
        path = paths[key].as_posix()
        assert sha256(raw[key]).hexdigest() == guards[path]
        sources[key] = archive.read('tree/' + path).decode()

def replace(key, anchor, update):
    """🔏 Replace a unique authored span."""
    body = sources[key]
    if '\r\n' in body:
        anchor, update = (s.replace('\n', '\r\n') for s in (anchor, update))
    assert body.count(anchor) == 1, (key, anchor)
    sources[key] = body.replace(anchor, update)

replace('gate', 'impl Default for PreparedRenderGate {', '''/// 🔐 Borrows the exact candidate through the acknowledgement commit.
pub struct PreparedRenderAcknowledgement<'a> {
    pending: &'a mut Option<PendingPresentedPacket>,
    last_valid: &'a mut Option<PreparedRenderPacket>,
}

impl PreparedRenderAcknowledgement<'_> {
    /// 🏁 Publishes the already validated packet and returns the previous owner.
    pub fn commit(self) -> PreparedRenderReplacement {
        let pending = self.pending.take().expect("borrowed acknowledgement owns the pending packet");
        PreparedRenderReplacement { previous: self.last_valid.replace(pending.packet) }
    }
}

impl Default for PreparedRenderGate {''')
replace('gate', '''    pub fn acknowledge_presented(&mut self, witness: PreparedPresenterWitness) -> Result<PreparedRenderReplacement, PreparedPresenterWitness> {
        let Some(pending) = self.pending.as_ref() else { return Err(witness) };
        if pending.sequence != witness.sequence || pending.packet.scene_revision != witness.scene_revision || pending.packet.preview_generation != witness.preview_generation {
            return Err(witness);
        }
        let Some(pending) = self.pending.take() else { return Err(witness) };
        let previous = self.last_valid.replace(pending.packet);
        Ok(PreparedRenderReplacement { previous })
    }''', '''    /// 🎫 Validates the witness while borrowing the commit state exclusively.
    pub fn reserve_acknowledgement(&mut self, witness: &PreparedPresenterWitness) -> Option<PreparedRenderAcknowledgement<'_>> {
        self.pending_presented(witness)?;
        Some(PreparedRenderAcknowledgement { pending: &mut self.pending, last_valid: &mut self.last_valid })
    }

    pub fn acknowledge_presented(&mut self, witness: PreparedPresenterWitness) -> Result<PreparedRenderReplacement, PreparedPresenterWitness> {
        self.reserve_acknowledgement(&witness).map(PreparedRenderAcknowledgement::commit).ok_or(witness)
    }''')
replace('raster', '''#[derive(Clone)]
pub struct RuntimeRasterOperationAuthority(pub Arc<RuntimeRasterOperationAuthorityInner>);''', '''#[derive(Clone)]
pub struct RuntimeRasterOperationAuthority(pub Arc<RuntimeRasterOperationAuthorityInner>);

/// 🔐 Keeps the matching raster operation unchanged until the frame commits.
pub struct RasterOperationRelease<'a> {
    current: std::sync::MutexGuard<'a, Option<ui_gpu::RasterTextureWitness>>,
}

impl RasterOperationRelease<'_> {
    pub fn commit(mut self) {
        *self.current = None;
    }
}''')
replace('raster', "    pub fn release(&self, witness: ui_gpu::RasterTextureWitness) -> Result<(), &'static str> {", '''    /// 🎫 Attempts the exclusive release reservation without blocking the presentation turn.
    pub fn try_reserve_release(&self, witness: ui_gpu::RasterTextureWitness) -> Result<Option<RasterOperationRelease<'_>>, &'static str> {
        let current = match self.0.current.try_lock() {
            Ok(current) => current,
            Err(std::sync::TryLockError::WouldBlock) => return Ok(None),
            Err(std::sync::TryLockError::Poisoned(_)) => return Err("raster operation authority was poisoned"),
        };
        if *current != Some(witness) {
            return Err("raster operation authority was stale or duplicated");
        }
        Ok(Some(RasterOperationRelease { current }))
    }

    pub fn release(&self, witness: ui_gpu::RasterTextureWitness) -> Result<(), &'static str> {''')
replace('presenter', '''                if !semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell).acknowledge_presented_input(input, input_candidate) {
                    return Ok(AppPresentStep::Pending);
                }
                cursor.has_animated_primitives = packet.has_animated_primitives();''', '''                let has_animated_primitives = packet.has_animated_primitives();
                let raster_release = match self.raster_operation_authority.try_reserve_release(raster_witness) {
                    Ok(Some(release)) => release,
                    Ok(None) => return Ok(AppPresentStep::Pending),
                    Err(error) => {
                        cursor.frame.packet = self.gate.abort_pending();
                        cursor.phase = AppPresentPhase::Aborted;
                        return Err(error.to_owned());
                    }
                };
                let Some(gate_acknowledgement) = self.gate.reserve_acknowledgement(witness) else {
                    cursor.phase = AppPresentPhase::Aborted;
                    return Err("prepared frame presenter witness was stale before input commit".to_owned());
                };
                if !semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell).acknowledge_presented_input(input, input_candidate) {
                    return Ok(AppPresentStep::Pending);
                }
                let mut replacement = gate_acknowledgement.commit();
                raster_release.commit();
                cursor.has_animated_primitives = has_animated_primitives;''')
replace('presenter', '''                let Some(witness) = cursor.witness.take() else { return Err("prepared frame presenter witness was lost during acknowledgement".to_string()) };
                let mut replacement = match self.gate.acknowledge_presented(witness) {
                    Ok(replacement) => replacement,
                    Err(_) => {
                        cursor.phase = AppPresentPhase::Aborted;
                        return Err("prepared frame presenter witness was stale or duplicated".to_string());
                    }
                };
                drop(runtime);
                self.raster_operation_authority.release(raster_witness).map_err(str::to_owned)?;''', '''                cursor.witness = None;
                drop(runtime);''')

replace('cursor', '/// ⌛️ Times every successful advancement, including metadata and phase-only transitions.', '''/// 📊 Reports timing faults without replacing an already completed surface receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparedGpuPresentDiagnostic {
    ClockLost,
    SustainedOverrun { run: u32, elapsed_us: u64 },
}

/// ⌛️ Times every successful advancement, including metadata and phase-only transitions.''')
replace('cursor', '''    let elapsed = now().and_then(|now| now.checked_sub(started)).ok_or_else(|| "prepared GPU opportunity lost its monotonic clock".to_string())?;''', '''    let elapsed = now().and_then(|now| now.checked_sub(started));
    if complete && opportunity == PreparedGpuPresentPhase::Present {
        cursor.present_diagnostic = match elapsed {
            Some(elapsed_us) => match admit_prepared_gpu_opportunity(cursor.overrun_run, elapsed_us) {
                Ok(run) => { cursor.overrun_run = run; None }
                Err(run) => {
                    cursor.overrun_run = run;
                    Some(PreparedGpuPresentDiagnostic::SustainedOverrun { run, elapsed_us })
                }
            },
            None => Some(PreparedGpuPresentDiagnostic::ClockLost),
        };
        return Ok(true);
    }
    let elapsed = elapsed.ok_or_else(|| "prepared GPU opportunity lost its monotonic clock".to_string())?;''')
replace('cursor', '    pub(super) overrun_run: u32,', '''    pub(super) overrun_run: u32,
    present_diagnostic: Option<PreparedGpuPresentDiagnostic>,''')
replace('cursor', 'abandonment_slot: slot as u8, overrun_run: 0 })', 'abandonment_slot: slot as u8, overrun_run: 0, present_diagnostic: None })')
replace('cursor', '    pub fn begin_close(&mut self) {', '''    pub fn is_ready_for_platform_present(&self) -> bool {
        self.phase == PreparedGpuPresentPhase::Present
    }

    pub fn take_present_diagnostic(&mut self) -> Option<PreparedGpuPresentDiagnostic> {
        self.present_diagnostic.take()
    }

    pub fn begin_close(&mut self) {''')
replace('cursor', '            overrun_run: self.overrun_run,', '            overrun_run: self.overrun_run,\n            present_diagnostic: self.present_diagnostic.take(),')
replace('gpu', '            if !cursor.matches(packet) {', '            if !complete && !cursor.matches(packet) {')
replace('draw', 'pub use present_cursor_and_helpers::PreparedGpuPresentCursor;', 'pub use present_cursor_and_helpers::{PreparedGpuPresentCursor, PreparedGpuPresentDiagnostic};')
replace('presenter', '                let outcome = self.gpu.prepared_present_step(packet, gpu_cursor);', '''                let outcome = self.gpu.prepared_present_step(packet, gpu_cursor);
                if let Some(diagnostic) = gpu_cursor.take_present_diagnostic() {
                    log_debug_once_per_transition("present-completed-timing", true, &format!("prepared surface completion timing: {diagnostic:?}"));
                }''')

bases = {path.as_posix(): sha256(raw[key]).hexdigest() for key, path in paths.items()}
manifest = dict(version=1, id='wgpu-present-commit-authority-dec13', lane='agent',
                title='Reserve Prepared Presenter Acknowledgements Before Publishing Input', bases=bases)
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
entries.update(('tree/' + path.as_posix(), sources[key].encode()) for key, path in paths.items())
out = ticket / '🗑️generated' / 'wgpu-present-commit-authority-dec13.zip'
with ZipFile(out, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(out) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(out.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))
