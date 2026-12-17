from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
parent = out / 'wgpu-mounted-canvas-stable-preparation-dec13.zip'
revision = out / 'wgpu-canvas-scene-content-revision-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest() == '897e09b45e9dfec104a5a2913e3b99e14eb06f092f364dd32e9a279c3743065b'
with ZipFile(parent) as z:
    manifest = json.loads(z.read('stage.json'))
    def pick(suffix):
        n = next(n for n in z.namelist() if n.endswith(suffix))
        return Path(n.removeprefix('tree/')), z.read(n).decode()
    ui, old_ui = pick('🏁️ui-state-and-presented-input/🦀️.rs')
    ledger, old_ledger = pick('🎯️chrome-ledger/🦀️.rs')
    panels, old_panels = pick('🪀️view-panels/🖱️pointer-input/🦀️.rs')
    scene, old_scene = pick('🖱️scene-interaction/🦀️.rs')
    presenter, old_presenter = pick('🎬️present-step-inner/🦀️.rs')
candidate = {ui: old_ui, ledger: old_ledger, panels: old_panels, scene: old_scene, presenter: old_presenter}
def change(path, old, new):
    text = candidate[path]
    assert text.count(old) == 1, (path, old, text.count(old))
    candidate[path] = text.replace(old, new, 1)

anchor = '    /// 📐️ Resolves the exact candidate scene node and painted rectangle for one presented node.\n'
added = '''    /// 🪪 Checks the mounted source against the sealed candidate tree itself.
    pub fn candidate_component_scene_content_matches(
        &self, input_witness: u64, source: &UiComponentSceneWitness<'_>,
        node_id: NodeId, document_revision: u64, content_revision: u64,
    ) -> bool {
        let Some(window) = self.windows.get(source.window_id).filter(|window|
            window.closing.is_none() && window.accessibility_generation == source.window_generation
            && window.revision == document_revision
            && window.sealed_input_candidate.is_some_and(|(candidate, base)|
                candidate == input_witness && base == window.presented_interaction_epoch)) else { return false };
        if window.tree.document_node(source.document_id) != Some(node_id) { return false }
        let Some(node) = window.tree.node(node_id) else { return false };
        let UiNode::ComponentScene(scene) = &node.spec.0 else { return false };
        node.key.borrowed() == source.key && node.component_generation() == source.component_generation
            && node.content_revision == content_revision && scene.host_id == source.host_id
            && scene.component_kind == source.kind && scene.surface_id == source.surface_id
    }

    /// 📄 Returns the revision belonging to the candidate tree, including after an earlier presentation.
    pub fn candidate_tree_revision(&self, window_id: &str) -> Option<u64> {
        self.windows.get(window_id).filter(|window| window.closing.is_none()).map(|window| window.revision)
    }

'''
change(ui, anchor, added + anchor)
old = '''    pub fn acknowledge_presented_input_after<E>(
        &mut self, witness: u64, present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        if self.windows.values().any(|window| window.presented_source.is_some())
            || !self.presented_input_candidate_matches(witness)
        {
            return Ok(false);
        }
        present()?;'''
new = '''    pub fn acknowledge_presented_input_after<E>(
        &mut self, witness: u64, present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        self.acknowledge_presented_input_after_checked(witness, &mut (), |_, _| true, |_| present())
    }

    /// 🔒 Validates frame-owned claims against the candidate while holding its exclusive acknowledgement borrow.
    pub fn acknowledge_presented_input_after_checked<C, E>(
        &mut self, witness: u64, context: &mut C,
        validate: impl FnOnce(&Self, &mut C) -> bool,
        present: impl FnOnce(&mut C) -> Result<(), E>,
    ) -> Result<bool, E> {
        if self.windows.values().any(|window| window.presented_source.is_some())
            || !self.presented_input_candidate_matches(witness) || !validate(self, context)
        {
            return Ok(false);
        }
        present(context)?;'''
change(ui, old, new)
old = '''pub fn acknowledge_presented_input_after<E>(
    witness: u64, present: impl FnOnce() -> Result<(), E>,
) -> Result<bool, E> {
    let visible = ACCESSIBILITY_VISIBLE_WINDOWS.borrow().staging.clone();'''
new = '''pub use semio_ui_wgpu_engine::Ui as CandidateUi;

pub fn acknowledge_presented_input_after<E>(
    witness: u64, present: impl FnOnce() -> Result<(), E>,
) -> Result<bool, E> {
    acknowledge_presented_input_after_checked(witness, &mut (), |_, _| true, |_| present())
}

/// 🔐 Validates frame claims while the retained engine is exclusively borrowed.
pub fn acknowledge_presented_input_after_checked<C, E>(
    witness: u64, context: &mut C,
    validate: impl FnOnce(&semio_ui_wgpu_engine::Ui, &mut C) -> bool,
    present: impl FnOnce(&mut C) -> Result<(), E>,
) -> Result<bool, E> {
    let visible = ACCESSIBILITY_VISIBLE_WINDOWS.borrow().staging.clone();'''
change(ledger, old, new)
change(ledger, 'if !engine.acknowledge_presented_input_after(witness, present)? {', 'if !engine.acknowledge_presented_input_after_checked(witness, context, validate, present)? {')
old = '''    pub fn acknowledge_presented_input_after<E>(
        &mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness,
        present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        if !self.input.presented_input_candidate_matches(witness) {'''
new = '''    pub fn acknowledge_presented_input_after<E>(
        &mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness,
        present: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        self.acknowledge_presented_input_after_checked(input, witness, &mut (), |_, _| true, |_| present())
    }

    /// 🔐 Keeps frame-owned candidate validation and presentation in one exclusive turn.
    pub fn acknowledge_presented_input_after_checked<C, E>(
        &mut self, input: &mut InputState<ActionDescriptor>, witness: PresentedInputCandidateWitness,
        context: &mut C, validate: impl FnOnce(&semio_renderer_wgpu_ui_engine_dump::chrome_ledger::CandidateUi, &mut C) -> bool,
        present: impl FnOnce(&mut C) -> Result<(), E>,
    ) -> Result<bool, E> {
        if !self.input.presented_input_candidate_matches(witness) {'''
change(panels, old, new)
change(panels, 'chrome_ledger::acknowledge_presented_input_after(witness.0, present)?', 'chrome_ledger::acknowledge_presented_input_after_checked(witness.0, context, validate, present)?')
claim = 'crate::canvas_mounted_source_acquire::CanvasMountedSourceClaim'
change(scene, 'pub trait CanvasMountedPayload: Any + Send {', 'pub trait CanvasMountedPayload: Any + Send {\n    fn source_claim(&self) -> ' + claim + ';')
change(scene, '    painter: MountedPainter,\n    update: CanvasSceneUpdate,', '    painter: MountedPainter,\n    source_claim: ' + claim + ',\n    update: CanvasSceneUpdate,')
change(scene, 'pub fn new(painter: CanvasGroupPainter, update: CanvasSceneUpdate, bounds: Rect, hit_control: String) -> Self {', 'pub fn new(painter: CanvasGroupPainter, update: CanvasSceneUpdate, bounds: Rect, hit_control: String, source_claim: ' + claim + ') -> Self {')
change(scene, '            painter: MountedPainter::Private(painter), update, bounds,', '            painter: MountedPainter::Private(painter), source_claim, update, bounds,')
change(scene, '        hit_control:&mut Option<String>,\n        bounds:Rect,', '        hit_control:&mut Option<String>,\n        source_claim:&mut Option<' + claim + '>,\n        bounds:Rect,')
change(scene, 'let (Some(paint),Some(scene),Some(control))=(painter.as_ref(),update.as_ref(),hit_control.as_ref()) else { return Ok(None); };', 'let (Some(paint),Some(scene),Some(control),Some(claim))=(painter.as_ref(),update.as_ref(),hit_control.as_ref(),source_claim.as_ref()) else { return Ok(None); };')
change(scene, 'if !paint.matches_frame(bounds,scene.viewport) || control.as_str()!=scene.owner.host_id {', 'if !paint.matches_frame(bounds,scene.viewport) || control.as_str()!=scene.owner.host_id || claim.node!=scene.owner.node || claim.document!=scene.owner.document_id || claim.window_generation!=scene.owner.window_generation || claim.component_generation!=scene.owner.component_generation {')
change(scene, '            hit_control.take().expect("paid Canvas hit target"),\n        ));', '            hit_control.take().expect("paid Canvas hit target"),\n            source_claim.take().expect("paid Canvas source claim"),\n        ));')
change(scene, 'impl CanvasMountedPayload for CanvasGroupedMountedScene {', 'impl CanvasMountedPayload for CanvasGroupedMountedScene {\n    fn source_claim(&self) -> ' + claim + ' { self.source_claim }')
change(scene, '            && slot.component_generation == owner.component_generation\n            && slot.rect == self.bounds', '            && slot.component_generation == owner.component_generation\n            && slot.content_revision == self.source_claim.content_revision\n            && slot.rect == self.bounds')
anchor = '/// 🏁 Publishes a sealed group of Canvas updates with its checked platform presentation.\n'
added = '''/// 🪪 Revalidates every staged source against the locked candidate immediately before presentation.
pub fn candidate_canvas_frame_matches(outputs: &mut SceneFrameOutputBatch, engine: &semio_ui_wgpu_engine::Ui, witness: u64) -> bool {
    if outputs.failed() { return false }
    if outputs.is_empty() { return true }
    let Some(documents) = outputs.prepared_documents_mut::<CanvasMountedFrameEffects>() else { return false };
    for document in documents {
        let Some(document) = document.filter(|d| d.prepared && !d.failed && !d.closing) else { return false };
        for payload in document.slots[..document.len].iter() {
            let Some(payload) = payload.as_ref() else { return false };
            let Some(update) = payload.acceptance_update() else { return false };
            let owner = &update.owner;
            let claim = payload.source_claim();
            if claim.node != owner.node || claim.document != owner.document_id || claim.window_generation != owner.window_generation || claim.component_generation != owner.component_generation { return false }
            let source = semio_ui_retained_tree::reconcile::UiComponentSceneWitness {
                document_id: owner.document_id, host_id: &owner.host_id, window_id: &owner.window_id,
                window_generation: owner.window_generation, component_generation: owner.component_generation,
                key: owner.key.borrowed(), kind: owner.kind, surface_id: &owner.surface_id,
            };
            if !engine.candidate_component_scene_content_matches(witness, &source, claim.node, claim.document_generation, claim.content_revision) { return false }
        }
    }
    true
}

'''
change(scene, anchor, added + anchor)
change(scene, 'pub use canvas_mounted_frame_effects::{CanvasMountedFrameEffects, CanvasMountedPayload, CanvasFrameCommitError, commit_prepared_canvas_frame};', 'pub use canvas_mounted_frame_effects::{CanvasMountedFrameEffects, CanvasMountedPayload, CanvasFrameCommitError, commit_prepared_canvas_frame, candidate_canvas_frame_matches};')
old = '''                use semio_renderer_wgpu_ui_engine::scene_interaction::{commit_prepared_canvas_frame, CanvasFrameCommitError};
                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)
                    .acknowledge_presented_input_after(input, input_candidate, || {
                        commit_prepared_canvas_frame(&mut cursor.frame.frame_effects, app_now_ms(), || {'''
new = '''                use semio_renderer_wgpu_ui_engine::scene_interaction::{candidate_canvas_frame_matches, commit_prepared_canvas_frame, CanvasFrameCommitError};
                let canvas_superseded = std::cell::Cell::new(false);
                let result = semio_renderer_wgpu_shell_view_panels::PanelsViewCtx::of(shell)
                    .acknowledge_presented_input_after_checked(input, input_candidate, &mut cursor.frame.frame_effects,
                    |engine, outputs| { let valid = candidate_canvas_frame_matches(outputs, engine, input_candidate.0); canvas_superseded.set(!valid); valid }, |outputs| {
                        commit_prepared_canvas_frame(outputs, app_now_ms(), || {'''
change(presenter, old, new)
change(presenter, '                    Ok(false) | Err(CanvasFrameCommitError::Pending) => return Ok(AppPresentStep::Pending),', '''                    Ok(false) if canvas_superseded.get() => {
                        drop(gate_acknowledgement);
                        drop(raster_release);
                        cursor.frame.packet = self.gate.abort_pending();
                        cursor.phase = AppPresentPhase::Aborted;
                        return Ok(AppPresentStep::Pending);
                    }
                    Ok(false) | Err(CanvasFrameCommitError::Pending) => return Ok(AppPresentStep::Pending),''')
bases = {str(p): manifest['bases'][str(p)] for p in candidate}
dependencies = {str(p): {'stage': parent.stem, 'sha256': sha256(old.encode()).hexdigest()} for p, old in [(ui, old_ui), (ledger, old_ledger), (panels, old_panels), (scene, old_scene), (presenter, old_presenter)]}
stage = {'version': 1, 'id': 'wgpu-canvas-candidate-present-guard-dec13', 'lane': 'agent', 'title': 'Validate Canvas Candidate During Presentation', 'bases': bases, 'dependencies': dependencies, 'requires': {'parent': sha256(parent.read_bytes()).hexdigest(), 'content_revision': sha256(revision.read_bytes()).hexdigest(), 'source_claim': 'f5023e8b73f3c1cc0800dc51f5a54950079ae321b2ff3698757684389e8fa0a1', 'candidate_revision_capture_and_mutation_coverage': 'required before activation'}}
dest = out / (stage['id'] + '.zip')
with ZipFile(dest, 'w') as z:
    entries = {'stage.json': json.dumps(stage, ensure_ascii=False, sort_keys=True).encode(), **{'tree/' + str(p): text.encode() for p, text in candidate.items()}}
    for path, data in sorted(entries.items()): z.writestr(ZipInfo(path), data, compress_type=ZIP_DEFLATED)
print(sha256(dest.read_bytes()).hexdigest())
