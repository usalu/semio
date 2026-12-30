import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import _ from 'lodash';
const law=JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/image-create-events.json",import.meta.url)));
const source=law.source;
assert.deepEqual(_.map(['buffer','view','image'],(x)=>({buffer:'createBuffer',view:'createBufferView',image:'changeImage'})[x]),law.order);
assert.equal(Buffer.from(source.bytes).length,law.extent.length);
assert.equal(source.buffer,0); assert.equal(law.extent.offset,0); assert.equal(source.view,0);
console.log('image create event fixture passed');
