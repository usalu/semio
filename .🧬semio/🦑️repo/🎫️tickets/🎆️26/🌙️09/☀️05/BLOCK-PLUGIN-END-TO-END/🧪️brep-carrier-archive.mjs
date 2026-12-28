import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";

const fixture = JSON.parse(readFileSync('✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️carrier-boundaries.json', "utf8"));
const sourceId = new TextEncoder().encode(fixture.sourceId);
const pack = readFileSync(fixture.packPath);
const sha256 = value => createHash("sha256").update(value).digest("hex");
assert.equal(sha256(pack), fixture.packSha256);
function prefix(length) {
    const bytes = new Uint8Array(13);
    bytes.set([0x53, 0x42, 0x52, 0x50, 1, 2, 2]);
    const view = new DataView(bytes.buffer);
    view.setUint16(7, sourceId.length, true);
    view.setUint32(9, length, true);
    return bytes;
}
function header(bytes, extent, maxPack) {
    if (bytes.length < 13 || !Buffer.from(bytes.subarray(0, 5)).equals(Buffer.from([0x53, 0x42, 0x52, 0x50, 1]))) return null;
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    const unit = {1:"m", 2:"mm"}[bytes[5]], frame = {1:"right-handed-y-up", 2:"right-handed-z-up"}[bytes[6]];
    const idBytes = view.getUint16(7, true), packBytes = view.getUint32(9, true);
    if (!unit || !frame || idBytes < 1 || idBytes > 1024 || packBytes < 1 || packBytes > maxPack) return null;
    const offset = 13 + idBytes;
    return offset + packBytes === extent ? { unit, frame, offset, packBytes } : null;
}
for (const row of fixture.cases) {
    const bytes = prefix(row.packBytes);
    const total = 13 + sourceId.length + row.packBytes;
    assert.equal(header(bytes, total, fixture.inlinePackLimit) !== null, row.inline);
    assert.equal(header(bytes, total, fixture.archivePackLimit) !== null, row.archive);
}
const bytes = Buffer.concat([prefix(pack.length), sourceId, pack]);
const opened = header(bytes.subarray(0, 13), bytes.length, fixture.archivePackLimit);
assert.equal(opened.unit, fixture.unit);
assert.equal(opened.frame, fixture.frame);
assert.equal(new TextDecoder("utf-8", {fatal:true}).decode(bytes.subarray(13, opened.offset)), fixture.sourceId);
assert.deepEqual(bytes.subarray(opened.offset), pack);
assert.equal(header(bytes.subarray(0, 12), bytes.length, fixture.archivePackLimit), null);
assert.equal(header(bytes, bytes.length - 1, fixture.archivePackLimit), null);
console.log("Shared SBRP prefix, exact authored Pack bytes and distinct archive and inline limits verified with DataView");

const receiving = JSON.parse(readFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/📥️original/🧪️tests/🔣️.json', "utf8"));
const source = bytes.subarray(opened.offset);
const sameBytes = Buffer.from(source);
const owner = Symbol("source");
const distinctOwner = Symbol("source");
function authorized(candidate, candidateOwner) {
    return candidateOwner === owner && candidate.buffer === source.buffer
        && candidate.byteOffset === source.byteOffset && candidate.byteLength === source.byteLength;
}
assert.ok(authorized(source, owner));
assert.ok(!authorized(source, distinctOwner));
assert.deepEqual(sameBytes, source);
assert.ok(!authorized(sameBytes, owner));
for (const test of receiving.cases) {
    const cancelled = test.cancelAfter !== null;
    const output = !cancelled && authorized(source, owner) ? source : null;
    assert.equal(output ? "complete" : "closed", test.expected, test.label);
    if (output) assert.equal(sha256(output), fixture.packSha256);
}
console.log("Independent buffer reference checked exact storage identity and cancelled delivery");

const editor = JSON.parse(readFileSync('✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📂️brep-import/🧪️tests/🔣️.json', "utf8"));
const loan = Object.freeze({ operation: editor.operation, generation: 1, instance: 4, document: "block3d", revision: "02".repeat(32) });
const loanKeys = Object.keys(loan);
for (const test of editor.cases) {
    const current = {...loan, revision: test.end === "foreignRevision" ? "03".repeat(32) : loan.revision};
    const cancelled = test.end === "cancel";
    const previouslyReady = test.afterReady === true;
    const complete = previouslyReady || test.turn === undefined;
    const validLoan = loanKeys.every(key => loan[key] === current[key]);
    const exactOutput = complete && validLoan && !cancelled && authorized(source, owner) ? source : null;
    assert.equal(Boolean(exactOutput), test.end === "ready");
    if (exactOutput) assert.equal(sha256(exactOutput), fixture.packSha256);
}
console.log("Independent reference checked the editor's cancelling and stale loan cases before and after preparation");
