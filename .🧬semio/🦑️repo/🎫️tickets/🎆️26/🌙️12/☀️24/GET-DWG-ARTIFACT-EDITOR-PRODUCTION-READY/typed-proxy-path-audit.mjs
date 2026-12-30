import {strict as assert} from 'node:assert';
const b='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/';
const edits=await Bun.file(b+'🧭️edits/🦀️.rs').text(),modify=await Bun.file(b+'🧭️edits/🔧️modify/🦀️.rs').text(),clipboard=await Bun.file(b+'🧭️edits/📋️clipboard/🦀️.rs').text(),diff=await Bun.file(b+'🧬️schema/🔺️diff/🦀️.rs').text();
function section(s,start,end){const i=s.indexOf(start),j=s.indexOf(end,i+start.length);assert.ok(i>=0&&j>i);return s.slice(i,j)}
const constructor=section(edits,'fn entity_object(','//#endregion 🔖️Objects');assert.ok(constructor.includes('..Default::default()'));
const duplicate=section(modify,'pub(crate) fn duplicate(', 'let fresh = object.handle;');assert.ok(duplicate.includes('draft.require(handle)?.clone()'));assert.ok(duplicate.includes('object.handle = draft.allocate()'));assert.ok(!duplicate.includes('entity_graphic'));
assert.ok(clipboard.includes('let mut copy = self.source.get(&child).copied().ok_or(DwgEditFault::InvalidClipboard)?.clone()'));assert.ok(!clipboard.includes('entity_graphic'));
const apply=section(diff,'pub fn apply_to_drawing(', '/// 🔧️ Applies the header part.');assert.ok(apply.includes('objects[row] = put.object.clone()'));assert.ok(!apply.includes('entity_graphic'));
const inverse=section(diff,'pub fn inverse(', 'impl MutationDiff<DwgSnapshot>');assert.ok(inverse.includes('object: objects[row].clone()'));
console.log('constructor defaults an object; duplicate, clipboard remap and infallible diff lack graphic guards; inverse clones source. No behavioral safety claim.');
