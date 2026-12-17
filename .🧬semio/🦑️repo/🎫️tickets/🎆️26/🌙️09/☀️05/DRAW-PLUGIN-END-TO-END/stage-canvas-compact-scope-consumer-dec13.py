"""🧩 Stage compact operations in the guarded Canvas painter and its close owner."""
from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
import json
import runpy
import subprocess

ticket=Path(__file__).resolve().parent;generated=ticket/'🗑️generated'
step=runpy.run_path(str(ticket/'stage-wgpu-group-stepped-painter-dec13.py'))
base=step['candidate']; candidate=base
def replace(old,new):
    global candidate
    assert candidate.count(old)==1,old
    candidate=candidate.replace(old,new,1)
replace('    ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>,','    ops: crate::compact_scope_buffer::CanvasCompactScopeBuffer,')
replace('    stack: Vec<(usize, semio_ui_draw_contract::GroupMark)>,','    stack: crate::compact_scope_stack::CanvasCompactScopeStack,')
replace('ops: Vec<semio_renderer_wgpu_scene_state::CanvasScopeOp>, sources:', 'ops: crate::compact_scope_buffer::CanvasCompactScopeBuffer, sources:')
replace('''        let mut stack = Vec::new();
        stack.try_reserve_exact(semio_ui_draw_contract::GROUP_ALPHA_DEPTH).map_err(|_| CanvasCandidatePaintError::Allocation)?;
        Ok(Self { layers, ops, sources, requests: Some(requests), stack, order: None, viewport, inner, item_limit, byte_limit, index: 0, serial: 0, phase: 0, overlay, checkerboard, empty })''','''        Ok(Self { layers, ops, sources, requests: Some(requests), stack: crate::compact_scope_stack::CanvasCompactScopeStack::default(), order: None, viewport, inner, item_limit, byte_limit, index: 0, serial: 0, phase: 0, overlay, checkerboard, empty })''')
replace('        use semio_renderer_wgpu_scene_state::{CanvasScopeIdentity, CanvasScopeOp};','        use crate::indexed_scope_planner::CanvasCompactScopeOp;\n        if !self.ops.matches_input(&self.layers) { return Err(CanvasCandidatePaintError::InvalidPlan); }')
old='semio_renderer_wgpu_canvas2d_host::paint(scene, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);'
at=candidate.rfind(old);assert at>candidate.index('pub struct CanvasGroupPainter')
candidate=candidate[:at]+candidate[at:].replace(old,'semio_renderer_wgpu_canvas2d_host::paint(scene, &self.layers, inner, (f64::from(viewport.x), f64::from(viewport.y), f64::from(viewport.zoom)), ctx.theme, ctx.draw);',1)
start=candidate.index('        match &self.ops[self.index] {')
end=candidate.index('                let sources = &self.sources;',start)
new='''        let operation = self.ops.get(self.index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
        match operation {
            op @ (CanvasCompactScopeOp::BeginGroup(_) | CanvasCompactScopeOp::BeginLayer(_)) => {
                if !self.stack.can_begin() { return Err(CanvasCandidatePaintError::InvalidPlan); }
                let (opacity, mode) = match op {
                    CanvasCompactScopeOp::BeginGroup(reference) => {
                        let group = self.layers.get(reference.layer).and_then(|layer| layer.groups.get(reference.depth)).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                        (group.opacity, group.blend_mode.as_str())
                    }
                    CanvasCompactScopeOp::BeginLayer(index) => {
                        let layer = self.layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                        (layer.opacity.unwrap_or(1.0), layer.blend_mode.as_deref().unwrap_or("normal"))
                    }
                    _ => return Err(CanvasCandidatePaintError::InvalidPlan),
                };
                self.serial = self.serial.checked_add(1).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let blend = canvas_group_blend(mode).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                let mark = ctx.draw.begin_group(inner, opacity, blend, true, self.serial).map_err(CanvasCandidatePaintError::Group)?;
                if !self.stack.begin(op, mark) { return Err(CanvasCandidatePaintError::InvalidPlan); }
            }
            op @ (CanvasCompactScopeOp::EndGroup(_) | CanvasCompactScopeOp::EndLayer(_)) => {
                let mark = self.stack.end(op).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
                ctx.draw.end_group(mark).map_err(CanvasCandidatePaintError::Group)?;
            }
            CanvasCompactScopeOp::Paint(index) => {
                let isolated_node = self.stack.isolates(index);
                let layer = self.layers.get(index).ok_or(CanvasCandidatePaintError::InvalidPlan)?;
'''
candidate=candidate[:start]+new+candidate[end:]
source=step['source']
patch=''.join(unified_diff(base.splitlines(keepends=True),candidate.splitlines(keepends=True),fromfile='guarded/'+str(source),tofile='guarded/'+str(source)))
(ticket/'canvas-compact-scope-consumer-dec13.patch').write_text(patch)

parts=(ticket/'canvas-painter-retirement-parts-dec13.rs').read_text()
parts=parts.replace('use crate::scope_retirement::CanvasScopePlanRetirement;','use crate::compact_scope_buffer::CanvasCompactScopeBuffer;')
parts=parts.replace('CanvasScopePlanRetirement','CanvasCompactScopeBuffer')
parts=parts.replace('self.plan.next_demand().ok()', 'self.plan.next_demand()')
parts=parts.replace('self.plan.close_step(grant).ok()?.1', 'self.plan.close_step(grant)?.1')
(ticket/'canvas-compact-retirement-parts-dec13.rs').write_text(parts)
close=(ticket/'canvas-painter-close-dec13.rs').read_text()
old='let plan = crate::scope_retirement::CanvasScopePlanRetirement::new(std::mem::take(&mut painter.ops));'
assert close.count(old)==1
close=close.replace(old,'let plan = std::mem::take(&mut painter.ops);')
old='''        if self.painter.stack.capacity() != 0 {
            let bytes = self.painter.stack.capacity().checked_mul(std::mem::size_of::<(usize, semio_ui_draw_contract::GroupMark)>()).ok_or(CanvasPainterCloseError::Capacity)?;
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: bytes, maximum_depth: 1, ..Default::default() });
        }
'''
assert close.count(old)==1
close=close.replace(old,'')
old='''        else if self.painter.stack.pop().is_some() {}
        else if self.painter.stack.capacity() != 0 { drop(std::mem::take(&mut self.painter.stack)); }
'''
assert close.count(old)==1
close=close.replace(old,'''        else if !self.painter.stack.is_empty() { self.painter.stack.clear(); }
''')
(ticket/'canvas-compact-painter-close-dec13.rs').write_text(close)

root=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d/🦀️.rs')
root_base=root.read_text()
root_candidate=root_base
for name,file in [('indexed_scope_planner','canvas-indexed-scope-planner-dec13.rs'),('compact_scope_buffer','canvas-compact-scope-buffer-dec13.rs'),('compact_scope_stack','canvas-compact-scope-stack-dec13.rs'),('compact_scope_build','canvas-compact-scope-build-dec13.rs')]:
    root_candidate+='\nmod '+name+' {\n'+(ticket/file).read_text().split('\n',1)[1]+'\n}\n'
root_candidate+='\npub use indexed_scope_planner::{CanvasGroupIndex, CanvasCompactScopeOp, CanvasIndexedPlanError, CanvasIndexedPlanStep, CanvasIndexedScopePlanner};\npub use compact_scope_buffer::{CanvasCompactBufferError, CanvasCompactScopeBuffer};\npub use compact_scope_build::{CanvasScopeBuildError, CanvasScopeBuildStep, CanvasCompactScopeBuild};\n'
root_patch=''.join(unified_diff(root_base.splitlines(keepends=True),root_candidate.splitlines(keepends=True),fromfile=str(root),tofile=str(root)))
(ticket/'canvas-compact-scope-modules-dec13.patch').write_text(root_patch)
guard={'painter_base_sha256':sha256(base.encode()).hexdigest(),'root_base_sha256':sha256(root_base.encode()).hexdigest(),'typed_peer_patch_sha256':sha256((ticket/'typed-canvas-gumball-dec13.patch').read_bytes()).hexdigest()}
(ticket/'canvas-compact-scope-consumer-guard-dec13.json').write_text(json.dumps(guard,indent=2)+'\n')
for index,body in enumerate((candidate,root_candidate,close,parts)):
    output=generated/f'compact-consumer-parse-{index}.rs';output.write_text(body)
    try:subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','-Zunpretty=ast-tree',str(output)],check=True,stdout=subprocess.DEVNULL)
    finally:output.unlink(missing_ok=True)
print('Compact Canvas scope consumer, owner and module sources passed Rust parsing')
