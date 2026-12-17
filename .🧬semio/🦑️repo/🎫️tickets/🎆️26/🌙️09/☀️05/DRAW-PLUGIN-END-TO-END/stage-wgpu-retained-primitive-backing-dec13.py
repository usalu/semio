"""🎟️ Stage paid primitive backing on the composed Draw group renderer bases."""

from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
input_archive = generated / 'wgpu-group-renderer-composed-dec13.zip'
with ZipFile(input_archive) as archive:
    manifest = json.loads(archive.read('stage.json'))
    roots = [key for key in manifest['bases'] if key.endswith('/🏷️types/🦀️.rs')]
    root, = roots
    types = root.rsplit('/', 1)[0]
    paths = {
        'root': root,
        'output': types + '/📋️draw-list-and-retained-output/🦀️.rs',
        'push': types + '/🖊️draw-list-queries-and-push/🦀️.rs',
        'backing': types + '/🎟️primitive-backing/🦀️.rs',
        'group': types + '/🫥️group-alpha/🦀️.rs',
    }
    sources = {key: archive.read('tree/' + path).decode() for key, path in paths.items() if key != 'backing'}
    bases = {path: manifest['bases'].get(path) for path in paths.values()}
assert not Path(paths['backing']).exists()
assert all(len(str(Path(path).resolve())) <= 256 for path in paths.values())

def replace(key, anchor, update, count=1):
    """🔏 Replace a unique authored span."""
    source = sources[key]
    if '\r\n' in source:
        anchor, update = (part.replace('\n', '\r\n') for part in (anchor, update))
    assert source.count(anchor) == count, (key, anchor)
    sources[key] = source.replace(anchor, update)

sources['backing'] = (ticket / 'wgpu-retained-primitive-backing-dec13.rs').read_text()
replace('root', 'use retained_append::RetainedAppendWork;', '''use retained_append::RetainedAppendWork;

#[path = "🎟️primitive-backing/🦀️.rs"]
mod primitive_backing;
use primitive_backing::PrimitiveBacking;''')
replace('output', '    pub(super) faulted: bool,', '    pub(super) faulted: bool,\n    pub(super) backing: Option<PrimitiveBacking>,')
replace('output', '''    pub fn try_reserve_retained_items(&mut self, items: usize) -> Result<(), RetainedOutputError> {
        if self.layers.is_empty()''', '''    pub fn try_reserve_retained_items(&mut self, items: usize) -> Result<(), RetainedOutputError> {
        self.reserve_retained_roots(items)?;
        let vertices = items.checked_mul(6).ok_or(RetainedOutputError::Capacity)?;
        let layer = self.layers.last_mut().ok_or(RetainedOutputError::Capacity)?;
        layer.ui_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_ui_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_raster_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.vector_vertices.try_reserve_exact(vertices).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_vector_vertices.try_reserve_exact(vertices).map_err(|_| RetainedOutputError::Allocation)?;
        layer.raster_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        Ok(())
    }

    fn reserve_retained_roots(&mut self, items: usize) -> Result<(), RetainedOutputError> {
        if self.layers.is_empty()''')
replace('output', '''        let vertices = items.checked_mul(6).ok_or(RetainedOutputError::Capacity)?;
        let layer = self.layers.last_mut().ok_or(RetainedOutputError::Capacity)?;
        layer.ui_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_ui_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_raster_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        layer.vector_vertices.try_reserve_exact(vertices).map_err(|_| RetainedOutputError::Allocation)?;
        layer.overlay_vector_vertices.try_reserve_exact(vertices).map_err(|_| RetainedOutputError::Allocation)?;
        layer.raster_instances.try_reserve_exact(items).map_err(|_| RetainedOutputError::Allocation)?;
        Ok(())
    }

    /// 🎫️ Starts''', '''        Ok(())
    }

    /// 🎫️ Starts''')
replace('output', '''    pub fn begin_retained_output(&mut self, item_limit: usize, byte_limit: usize) -> Result<(), RetainedOutputError> {
        if self.retained_append''', '''    pub fn begin_retained_output(&mut self, item_limit: usize, byte_limit: usize) -> Result<(), RetainedOutputError> {
        self.begin_retained_output_with_backing(item_limit, byte_limit, None)
    }

    /// 🧱 Starts a fresh layered candidate with paid primitive backing across every layer.
    pub fn begin_retained_layered_output(&mut self, item_limit: usize, byte_limit: usize) -> Result<(), RetainedOutputError> {
        if self.prepared_items != 0 || self.prepared_bytes != 0 {
            return Err(RetainedOutputError::AlreadyActive);
        }
        self.begin_retained_output_with_backing(item_limit, byte_limit, Some(PrimitiveBacking::new(byte_limit)))
    }

    fn begin_retained_output_with_backing(
        &mut self, item_limit: usize, byte_limit: usize, backing: Option<PrimitiveBacking>,
    ) -> Result<(), RetainedOutputError> {
        if self.retained_append''')
replace('output', '        self.try_reserve_retained_items(item_limit)?;', '''        if backing.is_some() {
            self.reserve_retained_roots(item_limit)?;
        } else {
            self.try_reserve_retained_items(item_limit)?;
        }''')
replace('output', 'bytes: 0, faulted: false });', 'bytes: 0, faulted: false, backing });')
replace('output', '''        if let Some(grant) = self.retained_output.as_mut() {
            let Some(next_items)''', '''        if let Some(grant) = self.retained_output.as_mut() {
            if grant.backing.is_some() && grant.faulted {
                return false;
            }
            let Some(next_items)''')

start = sources['push'].index('    /// 🪣️ The quad bucket')
end = sources['push'].index('    pub fn clear', start)
sources['push'] = sources['push'][:start] + '''    fn primitive_lane<T>(
        &mut self, count: usize, lane: impl FnOnce(&mut DrawLayer) -> &mut Vec<T>,
    ) -> Option<&mut Vec<T>> {
        if self.retained_output.as_ref().is_none_or(|grant| grant.backing.is_none()) {
            return Some(lane(self.active_layer()));
        }
        let grant = self.retained_output.as_mut()?;
        let backing = grant.backing.as_mut()?;
        if let Some(values) = self.layers.last_mut().map(lane) {
            if backing.reserve(values, count) {
                return Some(values);
            }
        }
        grant.faulted = true;
        None
    }

    fn push_ui_instance(&mut self, instance: UiInstance, overlay: bool) {
        if let Some(values) = self.primitive_lane(1, |layer| {
            if overlay { &mut layer.overlay_ui_instances } else { &mut layer.ui_instances }
        }) {
            values.push(instance);
        }
    }

    fn vector_lane(&mut self, count: usize, overlay: bool) -> Option<&mut Vec<VectorVertex>> {
        self.primitive_lane(count, |layer| {
            if overlay { &mut layer.overlay_vector_vertices } else { &mut layer.vector_vertices }
        })
    }

    fn push_raster_instance(&mut self, key: &str, instance: UiInstance) {
        let key = if let Some(grant) = self.retained_output.as_mut().filter(|grant| grant.backing.is_some()) {
            let Some(owned) = grant.backing.as_mut().and_then(|backing| backing.copy_key(key)) else {
                grant.faulted = true;
                return;
            };
            owned
        } else {
            key.to_owned()
        };
        let overlay = self.overlay_route > 0;
        if let Some(values) = self.primitive_lane(1, |layer| {
            if overlay { &mut layer.overlay_raster_instances } else { &mut layer.raster_instances }
        }) {
            values.push((key, instance));
        }
    }

''' + sources['push'][end:]
source = sources['push']
for pattern, overlay, count in [(r'self\.active_ui_instances\(\)\.push\(([^\n]+)\);', 'self.overlay_route > 0', 9),
                                (r'self\.active_layer\(\)\.overlay_ui_instances\.push\(([^\n]+)\);', 'true', 3)]:
    source, observed = re.subn(pattern, lambda m: f'self.push_ui_instance({m[1]}, {overlay});', source)
    assert observed == count, (pattern, observed)
sources['push'] = source
replace('push', 'self.active_raster_instances().push((key.to_owned(),UiInstance::raster_affine(rect,uv_rect,alpha,matrix)));',
        'self.push_raster_instance(key, UiInstance::raster_affine(rect, uv_rect, alpha, matrix));')
replace('push', 'self.active_raster_instances().push((key.to_string(), instance));',
        'self.push_raster_instance(key, instance);')
replace('push', '''        let layer = self.active_vector_vertices();
        layer.extend_from_slice''', '''        let Some(layer) = self.vector_lane(6, self.overlay_route > 0) else { return };
        layer.extend_from_slice''')
replace('push', '''        let layer = self.active_layer();
        layer.overlay_vector_vertices.extend_from_slice''', '''        let Some(layer) = self.vector_lane(6, true) else { return };
        layer.extend_from_slice''')
replace('push', '''        let layer = self.active_vector_vertices();
        for tri''', '''        let Some(layer) = self.vector_lane(vertices, self.overlay_route > 0) else { return };
        for tri''')
replace('push', '''        let layer = self.active_layer();
        for tri''', '''        let Some(layer) = self.vector_lane(vertices, true) else { return };
        for tri''')
replace('push', 'layer.overlay_vector_vertices.push(VectorVertex', 'layer.push(VectorVertex', 3)
replace('push', '''            let overlay = self.overlay_route > 0;
            self.active_layer();
            let layer_index''', '''            let overlay = self.overlay_route > 0;
            if self.primitive_lane(1, |layer| {
                if overlay { &mut layer.overlay_ui_instances } else { &mut layer.ui_instances }
            }).is_none() {
                return;
            }
            let layer_index''')

replace('push', '    pub fn clear(&mut self) {', '''    fn collect_retained_clip(
        backing: &mut PrimitiveBacking, rects: impl Iterator<Item = ScissorRect>,
    ) -> Result<ClipRegion, RetainedOutputError> {
        let mut scissors = PagedVec::new();
        for rect in rects {
            if !scissors.has_reserved_slot() {
                let bytes = scissors.next_allocation_bytes().map_err(|_| RetainedOutputError::Capacity)?;
                if !backing.charge(bytes) {
                    return Err(RetainedOutputError::LimitExceeded);
                }
                scissors.reserve_one_cold(bytes).map_err(|_| RetainedOutputError::Allocation)?;
            }
            scissors.push_reserved(rect).map_err(|_| RetainedOutputError::Capacity)?;
        }
        Ok(ClipRegion { scissors })
    }

    pub(super) fn retained_layer_clip(&mut self, offset: usize) -> Result<Option<ClipRegion>, RetainedOutputError> {
        let Some(clip) = self.clip_stack.iter().rev().nth(offset) else { return Ok(None) };
        let Some(grant) = self.retained_output.as_mut().filter(|grant| grant.backing.is_some()) else {
            return Ok(Some(clip.clone()));
        };
        let result = Self::collect_retained_clip(grant.backing.as_mut().unwrap(), clip.scissors.iter().copied());
        grant.faulted |= result.is_err();
        result.map(Some)
    }

    fn begin_retained_scanline_clip(&mut self, bands: &[[u32; 4]]) -> bool {
        let Some((items, bytes)) = bands.len().checked_add(2).zip(
            bands.len().checked_mul(size_of::<ScissorRect>()).and_then(|n| n.checked_add(size_of::<DrawLayer>()))
        ) else {
            self.retained_output.as_mut().unwrap().faulted = true;
            return false;
        };
        if !self.claim_retained_output(items, bytes) {
            return false;
        }
        let grant = self.retained_output.as_mut().unwrap();
        let backing = grant.backing.as_mut().unwrap();
        if !backing.reserve(&mut self.clip_stack, 1) {
            grant.faulted = true;
            return false;
        }
        let rects = bands.iter().map(|&[x, y, w, h]| ScissorRect { x, y, w, h });
        let result = if let Some(parent) = self.clip_stack.last() {
            if parent.scissors.len().checked_mul(bands.len()).is_none_or(|work| work > grant.item_limit) {
                grant.faulted = true;
                return false;
            }
            Self::collect_retained_clip(backing, parent.scissors.iter()
                .flat_map(|left| rects.clone().map(move |right| left.intersect(&right)))
                .filter(|rect| rect.w != 0 && rect.h != 0))
        } else {
            Self::collect_retained_clip(backing, rects)
        };
        let result = result.and_then(|clip| {
            let layer = Self::collect_retained_clip(backing, clip.scissors.iter().copied())?;
            Ok((clip, layer))
        });
        let Ok((clip, layer_clip)) = result else {
            grant.faulted = true;
            return false;
        };
        let extra = layer_clip.scissors.len().saturating_sub(bands.len());
        let Some(bytes) = extra.checked_mul(size_of::<ScissorRect>()) else {
            self.retained_output.as_mut().unwrap().faulted = true;
            return false;
        };
        if !self.claim_retained_output(extra, bytes) {
            return false;
        }
        self.clip_stack.push(clip);
        self.layers.push(DrawLayer {
            scissor: self.scissor_stack.last().copied(),
            clip: Some(layer_clip),
            foreground_of: self.active_foreground_of(),
            group: self.active_group(),
            ..DrawLayer::default()
        });
        true
    }

    pub fn clear(&mut self) {''')
replace('push', '        self.begin_clip_region(ClipRegion { scissors: bands.iter()', '''        if self.retained_output.as_ref().is_some_and(|grant| grant.backing.is_some()) {
            return self.begin_retained_scanline_clip(bands);
        }
        self.begin_clip_region(ClipRegion { scissors: bands.iter()''')
replace('push', '        self.scissor_stack.push(scissor);\n        self.layers.push(DrawLayer { scissor: Some(scissor), clip: self.clip_stack.last().cloned(),', '''        let Ok(clip) = self.retained_layer_clip(0) else { return };
        self.scissor_stack.push(scissor);
        self.layers.push(DrawLayer { scissor: Some(scissor), clip,''')
replace('push', '        self.scissor_stack.pop();\n        let parent = self.scissor_stack.last().copied();\n        self.layers.push(DrawLayer { scissor: parent, clip: self.clip_stack.last().cloned(),', '''        let Ok(clip) = self.retained_layer_clip(0) else { return };
        self.scissor_stack.pop();
        let parent = self.scissor_stack.last().copied();
        self.layers.push(DrawLayer { scissor: parent, clip,''')
replace('push', '        self.clip_stack.pop();\n        self.layers.push(DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(),', '''        let Ok(clip) = self.retained_layer_clip(1) else { return };
        self.clip_stack.pop();
        self.layers.push(DrawLayer { scissor: self.scissor_stack.last().copied(), clip,''')
replace('group', '        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip: self.clip_stack.last().cloned(),',
        '''        let clip = self.retained_layer_clip(0).map_err(|_| GroupError::Allocation)?;
        let layer = DrawLayer { scissor: self.scissor_stack.last().copied(), clip,''', 2)

candidate = dict(version=1, id='wgpu-retained-primitive-backing-dec13', lane='agent',
                 title='Admit Retained Primitive Backing Across Canvas Layers', bases=bases,
                 component=sha256(input_archive.read_bytes()).hexdigest())
entries = {'stage.json': json.dumps(candidate, ensure_ascii=False).encode()}
entries.update(('tree/' + paths[key], body.encode()) for key, body in sources.items())
path = generated / 'wgpu-retained-primitive-backing-dec13.zip'
with ZipFile(path, 'w', ZIP_DEFLATED) as archive:
    for name in sorted(entries):
        archive.writestr(ZipInfo(name), entries[name], compress_type=ZIP_DEFLATED)
with ZipFile(path) as archive:
    assert archive.testzip() is None
print(json.dumps(dict(stage=sha256(path.read_bytes()).hexdigest(), paths=len(bases)), ensure_ascii=False))
