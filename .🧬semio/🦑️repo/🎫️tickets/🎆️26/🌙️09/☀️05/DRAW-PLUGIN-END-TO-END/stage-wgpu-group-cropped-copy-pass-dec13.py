"""🧩 Prepare one cropped group copy with a shared scissor and shader origin."""

from difflib import unified_diff
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
input_patch = ticket / 'wgpu-group-blend-copy-pass-dec13.DRAFT.patch'
lines = input_patch.read_text().splitlines(keepends=True)
path = lines[0].removeprefix('--- a/').strip()
source = Path(path).read_text()
original = ''.join(line[1:] for line in lines[3:] if line.startswith('+'))
anchor = ''.join(line[1:] for line in lines[3:] if line.startswith(' '))
assert anchor and source.count(anchor) == 1

def replace(text, old, new):
    """🔏 Replace a unique draft anchor."""
    assert text.count(old) == 1, old
    return text.replace(old, new)

candidate = replace(original, '        encoder: &mut gpu_device::CommandEncoder,\n',
                    '        queue: &gpu_device::Queue,\n        encoder: &mut gpu_device::CommandEncoder,\n')
candidate = replace(candidate, '''        extent: gpu_device::Extent3d,
        scissor: ScissorRect,
        width: f32,
        height: f32,
    ) {
        encoder.copy_texture_to_texture(
            gpu_device::TexelCopyTextureInfo { texture: parent_texture, mip_level: 0, origin: gpu_device::Origin3d::ZERO, aspect: gpu_device::TextureAspect::All },
            gpu_device::TexelCopyTextureInfo { texture: scratch_texture, mip_level: 0, origin: gpu_device::Origin3d::ZERO, aspect: gpu_device::TextureAspect::All },
            extent,
        );''', '''        physical: ScissorRect,
        scratch_size: [u32; 2],
        opacity: f32,
        mode: u32,
    ) -> Result<(), &'static str> {
        let parameters_bits = prepared_group_copy_parameters(physical, [group.width, group.height], scratch_size, opacity, mode)
            .ok_or("prepared group copy exceeded its admitted attachment")?;
        if parent_texture.format() != group.texture.format() || scratch_texture.format() != parent_texture.format() {
            return Err("prepared group attachment formats differ");
        }
        queue.write_buffer(parameters, 0, bytemuck::bytes_of(&parameters_bits));
        encoder.copy_texture_to_texture(
            gpu_device::TexelCopyTextureInfo { texture: parent_texture, mip_level: 0, origin: gpu_device::Origin3d { x: physical.x, y: physical.y, z: 0 }, aspect: gpu_device::TextureAspect::All },
            gpu_device::TexelCopyTextureInfo { texture: scratch_texture, mip_level: 0, origin: gpu_device::Origin3d::ZERO, aspect: gpu_device::TextureAspect::All },
            gpu_device::Extent3d { width: physical.w, height: physical.h, depth_or_array_layers: 1 },
        );''')
candidate = replace(candidate, '        set_pass_scissor(&mut pass, Some(scissor), self.resources.surface_scale, width, height);',
                    '        pass.set_scissor_rect(physical.x, physical.y, physical.w, physical.h);')
candidate = replace(candidate, '        pass.draw(0..3, 0..1);\n    }',
                    '        pass.draw(0..3, 0..1);\n        Ok(())\n    }')
candidate = replace(candidate, 'Copies the actual parent to separately admitted scratch, then replaces it with the blended group.',
                    'Copies the admitted parent crop to scratch and replaces the same pixels with the blended group.')
params = '''
/// 📐 Checks that the copy, scissor and shader origin refer to the same admitted pixels.
fn prepared_group_copy_parameters(
    bounds: ScissorRect, surface: [u32; 2], scratch: [u32; 2], opacity: f32, mode: u32,
) -> Option<[u32; 4]> {
    if bounds.w == 0 || bounds.h == 0
        || bounds.x.checked_add(bounds.w)? > surface[0]
        || bounds.y.checked_add(bounds.h)? > surface[1]
        || bounds.w > scratch[0] || bounds.h > scratch[1]
        || !(0.0..=1.0).contains(&opacity) || mode > 15
    {
        return None;
    }
    Some([opacity.to_bits(), mode, bounds.x, bounds.y])
}
'''
updated = replace(source, anchor, candidate + anchor) + params
patch = ''.join(unified_diff(source.splitlines(keepends=True), updated.splitlines(keepends=True),
                              fromfile='a/' + path, tofile='b/' + path, n=2))
(ticket / 'wgpu-group-cropped-copy-pass-dec13.DRAFT.patch').write_text(patch)
out = generated / 'gcc'
out.mkdir(exist_ok=True)
(out / 'params.rs').write_text(params)
manifest = {'path': path, 'base': sha256(source.encode()).hexdigest(),
            'candidate': sha256(updated.encode()).hexdigest(), 'source': 'cropped-copy-only'}
with zipfile.ZipFile(generated / 'wgpu-group-cropped-copy-pass-dec13.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    archive.writestr('metadata.json', json.dumps(manifest, ensure_ascii=False))
    archive.writestr('candidate.rs', updated)
print(json.dumps(manifest, ensure_ascii=False))
