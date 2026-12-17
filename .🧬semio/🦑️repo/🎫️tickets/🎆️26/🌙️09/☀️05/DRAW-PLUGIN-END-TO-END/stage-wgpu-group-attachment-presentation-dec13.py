"""🏗️ Assemble the guarded group compositor and presentation ownership candidate."""

from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
draw = Path('🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw')
execution = draw / '🎮️execution'
factory = draw / '🔧️pipeline/🏭️factory'
paths = {
    'root': execution / '🦀️.rs',
    'gpu': execution / '🧠️gpu-context-and-meshes/🦀️.rs',
    'cursor': execution / '🎚️present-cursor-and-helpers/🦀️.rs',
    'present': execution / '🧷️prepared-upload-and-present-steps/🦀️.rs',
    'scalar': execution / '🖍️draw-scalar-encoding-and-raster-delegates/🦀️.rs',
    'attachments': execution / '🎟️group-attachments/🦀️.rs',
    'factory': factory / '🦀️.rs',
    'pipeline': factory / '🎯️gpu-targets-and-pipeline-resources/🦀️.rs',
    'effect': draw / '🔧️pipeline/🎬️execution/🎨️world-material-and-effect-encoding/🦀️.rs',
}
assert all(len(str(path.resolve())) <= 256 for path in paths.values())
raw = {key: path.read_bytes() if path.exists() else None for key, path in paths.items()}
assert {key for key, body in raw.items() if body is None} == {'attachments'}
sources = {key: body.decode().replace('\r\n', '\n') for key, body in raw.items() if body is not None}

def replace(key, anchor, update, count=1):
    """🔏 Replace a unique exact source span."""
    assert sources[key].count(anchor) == count, (key, anchor)
    sources[key] = sources[key].replace(anchor, update)

def add_before(key, anchor, body):
    """🪡 Insert at an exact source span."""
    replace(key, anchor, body + anchor)

sources['attachments'] = (ticket / 'wgpu-group-attachments-dec13.rs').read_text() + '\n' + (ticket / 'wgpu-group-close-runtime-dec13.rs').read_text()
add_before('root', '#[path = "🧠️gpu-context-and-meshes/🦀️.rs"]', '''#[path = "🎟️group-attachments/🦀️.rs"]
mod group_attachments;
use group_attachments::{GroupAttachments, GroupScratchSpec};

''')
add_before('gpu', '    pub(super) group_open:', '''    pub(super) group_blend: Option<(gpu_device::BindGroupLayout, gpu_device::RenderPipeline)>,
    group_grant: Option<semio_ui_prepared::PreparedGroupGrant>,
''')
add_before('gpu', '            group_open: Vec::new(),', '''            group_blend: None,
            group_grant: None,
''')
policy = (ticket / 'wgpu-group-policy-dec13.DRAFT.patch').read_text().splitlines(keepends=True)
cut = ''.join(line[1:] for line in policy if line.startswith('+') and not line.startswith('+++') and '/// 📐' not in line)
start = cut.index('    /// 🎟️ Installs')
cut = cut[start:].split('    /// 🏞️', 1)[0].replace('error.to_string()', 'format!("{error:?}")')
cut = cut.replace('        self.group_grant = Some(grant);', '''        if self.group_blend.is_none() {
            self.group_blend = Some(semio_ui_wgpu_draw_execution::create_prepared_group_blend_pipeline(
                &self.roots.device, self.color_target_format,
            ));
        }
        self.group_grant = Some(grant);''')
cut = cut.replace('    pub fn prepared_group_cut', '    /// 📐 Captures the device limits and active physical extent.\n    pub fn prepared_group_cut')
add_before('gpu', '    /// 🏞️ Creates an export device', cut)
replace('gpu', '        Ok(Self::from_device(self.roots.device.clone(), self.roots.queue.clone(), None, config, width as f32, height as f32, 1.0))',
        '''        let mut offscreen = Self::from_device(self.roots.device.clone(), self.roots.queue.clone(), None, config, width as f32, height as f32, 1.0);
        if let Some(grant) = self.group_grant {
            offscreen.configure_prepared_groups(grant)?;
        }
        Ok(offscreen)''')

add_before('cursor', '    pub(super) ui_batch:', '    pub(super) group_attachments: Option<GroupAttachments>,\n')
replace('cursor', 'clip_piece: 0, ui_batch: None,', 'clip_piece: 0, group_attachments: None, ui_batch: None,')
add_before('cursor', '        self.command = 0;\n        self.clip_piece = 0;\n        self.ui_batch = None;', '''        if let Some(attachments) = self.group_attachments.as_mut() {
            if attachments.retire_step() {
                self.group_attachments = None;
            }
            return false;
        }
''')
add_before('cursor', '            && self.ui_batch.is_none()', '            && self.group_attachments.is_none()\n')
add_before('cursor', '            ui_batch: self.ui_batch.take(),', '            group_attachments: self.group_attachments.take(),\n')

add_before('present', '        match cursor.phase {\n            PreparedGpuPresentPhase::EnsureTarget', '''        if let Some(cut) = packet.group_cut {
            let current = self.prepared_group_cut().ok_or("prepared group policy was missing")?;
            if cut.config != current.config || cut.grant != current.grant || cut.scale.to_bits() != current.scale.to_bits() {
                return Err("prepared group physical cut was stale".into());
            }
        }
''')
add_before('present', '                self.ensure_prepared_targets();', '''                if let Some(demand) = packet.group_demand.filter(|demand| demand.peak_depth != 0) {
                    if packet.group_cut.is_none() {
                        return Err("prepared group extent was missing".into());
                    }
                    let spec = GroupScratchSpec { width: self.width, height: self.height, format: self.color_target_format };
                    if cursor.group_attachments.is_none() {
                        self.group_open.try_reserve(usize::try_from(demand.peak_depth).map_err(|_| "prepared group depth overflowed")?)
                            .map_err(|_| "prepared group stack allocation failed")?;
                        cursor.group_attachments = GroupAttachments::reserve(&self.roots.device, spec, demand)?;
                    }
                    let Some(attachments) = cursor.group_attachments.as_mut() else { return Ok(false); };
                    if !attachments.prepare_step() {
                        return Ok(false);
                    }
                    if !attachments.is_ready_for(&self.roots.device, spec, demand) {
                        return Err("prepared group attachments were incomplete".into());
                    }
                }
''')
replace('present', 'self.encode_prepared_ui_batch(packet, batch)?;', 'self.encode_prepared_ui_batch(packet, batch, cursor.group_attachments.as_ref())?;')
replace('present', 'command.packet_overlay(), None)?;', 'command.packet_overlay(), None, cursor.group_attachments.as_ref())?;')
replace('present', 'command.packet_overlay(), Some(scissor))?;', 'command.packet_overlay(), Some(scissor), cursor.group_attachments.as_ref())?;')
replace('present', 'GpuContext::open_group_target(&self.group_targets, self.group_open.len())',
        'GpuContext::open_group_target(group_targets(cursor.group_attachments.as_ref(), &self.group_targets), self.group_open.len())')
add_before('root', '#[path = "🧠️gpu-context-and-meshes/🦀️.rs"]', '''fn group_targets<'a>(
    attachments: Option<&'a GroupAttachments>,
    unconfigured: &'a [Option<PreparedGroupTarget>],
) -> &'a [Option<PreparedGroupTarget>] {
    attachments.map_or(unconfigured, GroupAttachments::targets)
}

''')

replace('scalar', 'batch: PreparedUiBatch) ->', 'batch: PreparedUiBatch, attachments: Option<&GroupAttachments>) ->')
replace('scalar', 'scissor: Option<semio_ui_draw_contract::ScissorRect>) ->', 'scissor: Option<semio_ui_draw_contract::ScissorRect>, attachments: Option<&GroupAttachments>) ->')
replace('scalar', 'Self::open_group_target(&self.group_targets, self.group_open.len())',
        'Self::open_group_target(group_targets(attachments, &self.group_targets), self.group_open.len())', 5)
replace('scalar', '''                if self.group_targets.len() <= level {
                    self.group_targets.resize_with(level + 1, || None);
                }
                PreparedGroupTarget::ensure(&self.roots.device, &mut self.group_targets[level], self.width, self.height, self.color_target_format);
                let target = self.group_targets[level].as_ref().ok_or_else(|| "prepared group target was missing".to_string())?;''',
        '''                if attachments.is_none() {
                    if group.composite_space == semio_ui_draw_contract::GroupCompositeSpace::CanvasSrgb {
                        return Err("prepared Canvas group had no attachment lease".into());
                    }
                    if self.group_targets.len() <= level {
                        self.group_targets.resize_with(level + 1, || None);
                    }
                    PreparedGroupTarget::ensure(&self.roots.device, &mut self.group_targets[level], self.width, self.height, self.color_target_format);
                }
                let target = group_targets(attachments, &self.group_targets).get(level).and_then(Option::as_ref)
                    .ok_or("prepared group target was missing")?;''')
replace('scalar', '''                let Some(group) = self.group_open.pop() else { return Ok(()) };
                let level = self.group_open.len();
                let target = self.group_targets.get(level).and_then(Option::as_ref).ok_or_else(|| "prepared group target was missing".to_string())?;''',
        '''                let Some(group) = self.group_open.last().copied() else { return Ok(()) };
                let level = self.group_open.len() - 1;
                if group.composite_space == semio_ui_draw_contract::GroupCompositeSpace::CanvasSrgb {
                    let attachments = attachments.ok_or("prepared Canvas group had no attachment lease")?;
                    group_attachments::close_canvas_group(self, attachments, group, level)?;
                    self.group_open.pop();
                    return Ok(());
                }
                let targets = group_targets(attachments, &self.group_targets);
                let target = targets.get(level).and_then(Option::as_ref).ok_or("prepared group target was missing")?;''')
replace('scalar', '&self.group_targets.get(parent)', '&targets.get(parent)')
add_before('scalar', '                return Ok(());\n            }\n            _ => {}', '                self.group_open.pop();\n')

add_before('factory', 'pub use gpu_targets_and_pipeline_resources::{', 'pub use gpu_targets_and_pipeline_resources::create_prepared_group_blend_pipeline;\n')
shader = (ticket / 'wgpu-group-blend-pipeline-dec13.DRAFT.patch').read_text().splitlines(keepends=True)
addition = ''.join(line[1:] for line in shader[3:] if line.startswith('+'))
anchor = ''.join(line[1:] for line in shader[3:] if line.startswith(' '))
assert shader[0].removeprefix('--- a/').strip() == paths['pipeline'].as_posix()
add_before('pipeline', anchor, addition)
with ZipFile(ticket / '🗑️generated' / 'wgpu-group-cropped-copy-pass-dec13.zip') as archive:
    manifest = json.loads(archive.read('metadata.json'))
    assert manifest['path'] == paths['effect'].as_posix()
    assert manifest['base'] == sha256(raw['effect']).hexdigest()
    candidate = archive.read('candidate.rs')
    assert manifest['candidate'] == sha256(candidate).hexdigest()
    sources['effect'] = candidate.decode().replace('\r\n', '\n')

replace('gpu', '    pub(super) group_open: Vec<semio_ui_draw_contract::GroupAlpha>,\n', '')
replace('gpu', '            group_open: Vec::new(),\n', '')
replace('gpu', '        self.group_open.clear();\n', '')
add_before('cursor', '    pub(super) group_attachments:', '    pub(super) group_open: Vec<semio_ui_draw_contract::GroupAlpha>,\n')
replace('cursor', 'group_attachments: None, ui_batch:', 'group_open: Vec::new(), group_attachments: None, ui_batch:')
add_before('cursor', '        self.ui_batch = None;', '        self.group_open = Vec::new();\n')
add_before('cursor', '            && self.group_attachments.is_none()', '            && self.group_open.is_empty()\n')
add_before('cursor', '            group_attachments: self.group_attachments.take(),', '            group_open: std::mem::take(&mut self.group_open),\n')
replace('present', 'self.group_open.try_reserve', 'cursor.group_open.try_reserve')
replace('present', '                self.group_open.clear();\n', '')
replace('present', 'self.group_open.len()', 'cursor.group_open.len()')
replace('present', 'self.encode_prepared_ui_batch(packet, batch, cursor.group_attachments.as_ref())',
        'self.encode_prepared_ui_batch(packet, batch, cursor.group_attachments.as_ref(), cursor.group_open.len())')
replace('present', 'cursor.group_attachments.as_ref())?;', 'cursor.group_attachments.as_ref(), &mut cursor.group_open)?;', 2)
replace('scalar', 'batch: PreparedUiBatch, attachments: Option<&GroupAttachments>)',
        'batch: PreparedUiBatch, attachments: Option<&GroupAttachments>, group_depth: usize)')
replace('scalar', 'scissor: Option<semio_ui_draw_contract::ScissorRect>, attachments: Option<&GroupAttachments>)',
        'scissor: Option<semio_ui_draw_contract::ScissorRect>, attachments: Option<&GroupAttachments>, group_open: &mut Vec<semio_ui_draw_contract::GroupAlpha>)')
anchor = 'Self::open_group_target(group_targets(attachments, &self.group_targets), self.group_open.len())'
assert sources['scalar'].count(anchor) == 5
sources['scalar'] = sources['scalar'].replace(anchor, anchor.replace('self.group_open.len()', 'group_depth'), 1)
sources['scalar'] = sources['scalar'].replace('self.group_open.', 'group_open.')
add_before('scalar', '                let level = group_open.len();\n', '''                group_open.try_reserve(1).map_err(|_| "prepared group stack allocation failed")?;
''')

manifest = dict(version=1, id='wgpu-group-attachment-presentation-dec13', lane='agent',
                title='Own Admitted Group Attachments Through Prepared Presentation',
                bases={paths[key].as_posix(): sha256(original).hexdigest() if original is not None else None
                       for key, original in raw.items()})
entries = {'stage.json': json.dumps(manifest, ensure_ascii=False).encode()}
for key, path in paths.items():
    text = sources[key]
    if raw[key] and b'\r\n' in raw[key]:
        text = text.replace('\n', '\r\n')
    entries['tree/' + path.as_posix()] = text.encode()
output = ticket / '🗑️generated' / 'wgpu-group-attachment-presentation-dec13.zip'
with ZipFile(output, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(output) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(output.read_bytes()).hexdigest(), paths=len(paths)), ensure_ascii=False))
