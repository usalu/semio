import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const fixture=JSON.parse(await readFile(new URL('./dwg-keyboard-delete-fixture.json',import.meta.url),'utf8'));
const ids=fixture.entities.map(({id})=>id).sort();
const selected=fixture.expected.selected;
assert.deepEqual(ids,fixture.expected.initial);
assert.equal(new Set(ids).size,ids.length);
assert.equal(selected.length,1);
assert.ok(selected.every(id=>ids.includes(id)));
for(const line of fixture.entities){assert.equal(line.type,'LINE');assert.notDeepEqual(line.start,line.end);}
assert.deepEqual(fixture.expected.cancel,ids);
assert.deepEqual(fixture.expected.deleted,ids.filter(id=>!selected.includes(id)));
assert.deepEqual(fixture.expected.undo,ids);
assert.deepEqual(fixture.expected.redo,fixture.expected.deleted);
assert.deepEqual(fixture.locales.map(x=>x.locale),['en-US','de-DE']);
console.log('fixture: initial, cancel, delete, undo, redo and locales consistent');
