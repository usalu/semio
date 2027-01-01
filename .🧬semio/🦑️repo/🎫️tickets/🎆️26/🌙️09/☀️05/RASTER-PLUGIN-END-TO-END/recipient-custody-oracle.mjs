import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import isEqual from '../../../../../../../node_modules/lodash-es/isEqual.js';
const lines = (await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🖼️layer-preview/📨️recipient/🧪️tests/custody.tsv', import.meta.url), 'utf8')).trim().split('\n').slice(1);
for (const line of lines) {
 const [name, worker, close, actor, retained, terminal] = line.split('\t');
 const state = {retained: true, terminal: 'pending'};
 if (close !== 'short_grant' && actor !== 'none') state.terminal = 'retired';
 assert.ok(isEqual(state, {retained: retained === 'yes', terminal}), name);
 assert.ok(worker === 'ready' || worker === 'running');
}
console.log('independent custody reference: five cases passed');
