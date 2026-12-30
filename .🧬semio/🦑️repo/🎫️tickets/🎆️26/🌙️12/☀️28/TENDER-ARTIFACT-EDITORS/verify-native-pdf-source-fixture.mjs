import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {hexToBytes} from '@noble/hashes/utils.js';
const fixture = JSON.parse(await readFile(new URL('../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/pdf-source.json', import.meta.url), 'utf8'));
assert.deepEqual([...Buffer.from(fixture.originalHex, 'hex')], fixture.originalBytes);
assert.deepEqual([...hexToBytes(fixture.originalHex)], fixture.originalBytes);
console.log('Node and noble hex decoders agree with the shared PDF source fixture.');
