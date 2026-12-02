import { readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';

const base = new URL('./', import.meta.url);
const fixture = JSON.parse(readFileSync(fileURLToPath(new URL('xlsx-sparse-origin-cases.json', base)), 'utf8'));
const output = [];
const list = values => values.length ? values.join(',') : '-';
function materialize(length, removed, added) {
    const nodes = Array.from({ length }, (_, index) => 'o' + index);
    for (const index of [...removed].reverse()) nodes.splice(index, 1);
    for (const [ordinal, index] of added.entries()) nodes.splice(index, 0, 'a' + ordinal);
    return nodes;
}
function dense(length, removed, added) {
    const nodes = materialize(length, removed, added);
    const positions = Array.from({ length }, (_, index) => { const position = nodes.indexOf('o' + index); return position < 0 ? 'x' : position; });
    output.push(['V', length, list(removed), list(added), list(nodes), list(positions)].join('\t'));
    return { nodes, positions: positions.map(value => value === 'x' ? null : value) };
}
for (const test of fixture.cases) {
    if (test.finalOrigins) {
        const actual = dense(test.base, test.removed, test.added);
        assert.deepEqual(actual.nodes, test.finalOrigins, test.id);
        assert.deepEqual(actual.positions, test.originalPositions, test.id);
        if (test.followerOriginal !== undefined) {
            const nodes = actual.nodes.slice();
            nodes[actual.positions[test.followerOriginal]] = 'follower-patched';
            assert.equal(nodes[test.followerFinal], 'follower-patched');
            assert.equal(actual.nodes[test.followerFinal], 'o' + test.followerOriginal);
        }
    } else {
        for (const [index, expected] of test.finalSamples) output.push(['F', test.base, list(test.removed), list(test.added), index, expected].join('\t'));
        for (const [index, expected] of test.originalSamples) output.push(['O', test.base, list(test.removed), list(test.added), index, expected === null ? 'x' : expected].join('\t'));
    }
}
for (const bad of fixture.invalid) output.push(['I', bad.base, list(bad.removed), list(bad.added)].join('\t'));
for (let length = 0; length <= 6; length++) {
    for (let mask = 0; mask < 2 ** length; mask++) {
        const removed = Array.from({ length }, (_, index) => index).filter(index => mask & (2 ** index));
        for (let additions = 0; additions <= 3; additions++) {
            const finalLength = length - removed.length + additions;
            for (let addedMask = 0; addedMask < 2 ** finalLength; addedMask++) {
                const added = Array.from({ length: finalLength }, (_, index) => index).filter(index => addedMask & (2 ** index));
                if (added.length === additions) dense(length, removed, added);
            }
        }
    }
}
mkdirSync(fileURLToPath(new URL('🗑️generated/', base)), { recursive: true });
writeFileSync(fileURLToPath(new URL('🗑️generated/origin-oracle.tsv', base)), output.join('\n') + '\n');
console.log('PASS ' + output.length + ' neutral and exhaustive oracle records');
