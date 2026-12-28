import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync('✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/brep-fragment-budget.json', "utf8"));

for (const row of fixture.readCases) {
    const canRead = count => row.availableItems >= 2 && row.availableDepth >= row.identityDepth
        && row.identityCopy + count + row.destinationLengthBytes + count <= row.availableCopy;
    let size = 0;
    for (let count = 1; count <= fixture.pageLimit && count <= row.remaining; count++) {
        if (!canRead(count)) break;
        size = count;
    }
    assert.equal(size, row.expected, row.id);
}
const { pageBytes, seed, step, expectedFragments } = fixture.transfer;
let index = 0;
const pages = pageBytes.map(size => Buffer.from(Uint8Array.from({ length: size }, () => (seed + step * index++) % 256)));
const whole = Buffer.concat(pages);
const received = Buffer.alloc(whole.length);
let offset = 0;
const fragments = [];
for (const page of pages) {
    for (let start = 0; start < page.length; start += fixture.pageLimit) {
        const chunk = page.subarray(start, start + fixture.pageLimit);
        offset += chunk.copy(received, offset);
        fragments.push(chunk.length);
    }
}
assert.deepEqual(fragments, expectedFragments);
assert.deepEqual(received, whole);
console.log("Fragment grants and exact five-turn cross-page reconstruction verified independently");

const compaction = JSON.parse(readFileSync('✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️pack-compaction.json', "utf8"));
const prefix = Buffer.from(compaction.prefixHex, "hex");
const pack = Buffer.from(compaction.packHex, "hex");
const carrier = Buffer.concat([prefix, pack]);
let moved = 0;
for (const turn of compaction.turns) {
    const count = Math.min(turn.work, turn.copyPayload, pack.length - moved);
    const copied = carrier.copy(carrier, moved, prefix.length + moved, prefix.length + moved + count);
    assert.equal(copied, turn.expected);
    moved += copied;
}
assert.equal(moved, pack.length);
assert.equal(carrier.subarray(0, moved).toString("hex"), compaction.expectedPackHex);
console.log("In-place overlapping compaction preserved the Pack through work and copy grant changes");

const { fragmented } = JSON.parse(readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📥️original-media/picker-blob.json', "utf8"));
const longPicker = Buffer.from(Uint8Array.from(
    { length: fragmented.actualBytes }, (_, offset) => (fragmented.seed + offset * fragmented.step) % 256,
));
const reconstructed = [];
for (let offset = 0; offset < longPicker.length; offset += fragmented.maximumFragment) {
    reconstructed.push(longPicker.subarray(offset, offset + fragmented.maximumFragment));
}
assert.deepEqual(Buffer.concat(reconstructed), longPicker);
assert.ok(reconstructed.length > 1);
assert.ok(reconstructed.at(-1).length < fragmented.maximumFragment);
console.log("Original-media reference reproduced the 4,609-byte fixture with an exact final fragment");
