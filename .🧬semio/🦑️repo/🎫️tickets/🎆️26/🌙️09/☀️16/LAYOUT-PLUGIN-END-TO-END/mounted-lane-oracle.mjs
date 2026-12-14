import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const vectors = JSON.parse(readFileSync(new URL('./mounted-lane-vectors.json', import.meta.url), 'utf8'));
for (const {text, hash} of vectors) {
 let state = 0xcbf29ce484222325n;
 for (const byte of Buffer.from(text)) state = BigInt.asUintN(64, (state ^ BigInt(byte)) * 0x100000001b3n);
 assert.equal(state.toString(16).padStart(16, '0'), hash);
}
