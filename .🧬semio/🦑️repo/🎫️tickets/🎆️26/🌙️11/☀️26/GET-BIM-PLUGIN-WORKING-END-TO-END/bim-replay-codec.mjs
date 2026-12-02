import assert from "node:assert/strict";
import { createHash } from "node:crypto";
const MAX_INPUT_BYTES = 16 * 1024 * 1024;
const TYPES = { Uint8Array, Int8Array, Uint8ClampedArray, Uint16Array, Int16Array, Uint32Array, Int32Array, Float32Array, Float64Array, BigInt64Array, BigUint64Array, DataView };
function decode(value, blobs) {
  if (Array.isArray(value)) return value.map(item => decode(item, blobs));
  if (!value || typeof value !== "object") return value;
  const keys = Object.keys(value);
  if (Object.hasOwn(value, "$bimReplayBigInt")) { assert.deepEqual(keys, ["$bimReplayBigInt"]); assert.match(value.$bimReplayBigInt, /^-?(0|[1-9][0-9]*)$/u); return BigInt(value.$bimReplayBigInt); }
  if (Object.hasOwn(value, "$bimReplayUndefined")) { assert.deepEqual(keys, ["$bimReplayUndefined"]); assert.equal(value.$bimReplayUndefined, true); return undefined; }
  if (Object.hasOwn(value, "$bimReplayBlob")) {
    assert.deepEqual(keys.sort(), ["$bimReplayBlob", "$bimReplayType"].sort());
    const bytes = blobs.get(value.$bimReplayBlob); assert.ok(bytes, "missing replay blob");
    const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
    if (value.$bimReplayType === "ArrayBuffer") return buffer;
    const Type = TYPES[value.$bimReplayType]; assert.ok(Type, "unsupported replay byte type");
    return new Type(buffer);
  }
  const result = Object.create(null);
  for (const [key, item] of Object.entries(value)) { assert.notEqual(key, "__proto__"); result[key] = decode(item, blobs); }
  return result;
}
export function parseBimReplay(text) {
  assert.ok(Buffer.byteLength(text) <= MAX_INPUT_BYTES, "replay exceeds host capture bound");
  assert.ok(text.endsWith("\n"), "replay file truncated");
  const lines = text.slice(0, -1).split("\n"); assert.ok(lines.length > 1 && lines.every(Boolean), "empty replay record");
  const records = lines.map(line => JSON.parse(line)); const footer = records.pop();
  assert.equal(footer.kind, "capture-end", "capture footer absent"); assert.equal(footer.version, 1); assert.equal(footer.records, records.length); assert.equal(footer.overflow, false); assert.equal(footer.publicationStable, true);
  assert.equal(footer.publication?.receipt?.schema, "semio.plugin.component-receipt/v1"); assert.equal(footer.publication.receipt.pluginId, "bim");
  assert.match(footer.publication.receipt.wasmSha256, /^[0-9a-f]{64}$/u); assert.match(footer.publication.bridgeSha256, /^[0-9a-f]{64}$/u);
  return parseRecords(records, footer);
}
function parseRecords(records, footer) {
  const sessions = new Map();
  for (const row of records) {
    assert.ok(!["overflow", "host-overflow", "capture-error", "capture-end"].includes(row.kind), `incomplete capture: ${row.kind}`);
    assert.equal(typeof row.session, "string"); assert.ok(row.session.length > 0);
    if (!sessions.has(row.session)) sessions.set(row.session, { blobs: new Map(), calls: [] });
    const state = sessions.get(row.session);
    if (row.kind === "blob") {
      assert.ok(Number.isSafeInteger(row.id) && row.id >= 0 && !state.blobs.has(row.id)); assert.equal(typeof row.base64, "string");
      const bytes = Buffer.from(row.base64, "base64"); assert.equal(bytes.toString("base64"), row.base64, "noncanonical replay blob"); state.blobs.set(row.id, bytes); continue;
    }
    assert.ok(["actor-open", "poll", "empty-polls", "resolve-effect", "reject-effect", "start-job", "step-job", "cancel-job", "restore", "codec", "close-original", "take-download", "checkpoint", "hold-native-refusal", "cancel-original"].includes(row.kind), `unknown replay event: ${row.kind}`);
    const value = decode(row.value, state.blobs);
    if (row.kind === "empty-polls") assert.ok(Number.isSafeInteger(value.count) && value.count > 0 && value.count <= 4096 && value.budgetKey === JSON.stringify(value.budget), "invalid empty poll run");
    if (row.kind === "poll") assert.ok(Array.isArray(value.events) && value.events.length <= 1, "invalid actor poll");
    state.calls.push({kind:row.kind,value});
  }
  assert.ok(sessions.size > 0, "capture contains no worker session");
  for (const state of sessions.values()) assert.ok(state.calls.some(row => row.kind === "actor-open"), "worker session has no actor admission");
  return { footer, sessions };
}

export function parseBimReplayDiagnostic(text, raw, failure) {
  assert.ok(Buffer.byteLength(text) <= MAX_INPUT_BYTES, "diagnostic exceeds capture bound");
  const envelope = JSON.parse(text);
  assert.equal(envelope.kind, "diagnostic-prefix"); assert.equal(envelope.version, 1); assert.equal(envelope.incomplete, true);
  assert.match(envelope.rawSha256, /^[0-9a-f]{64}$/u); assert.match(envelope.failureSha256, /^[0-9a-f]{64}$/u);
  assert.equal(createHash("sha256").update(raw).digest("hex"),envelope.rawSha256,"raw evidence mismatch"); assert.equal(createHash("sha256").update(failure).digest("hex"),envelope.failureSha256,"failure evidence mismatch");
  const evidence = JSON.parse(failure); assert.ok(evidence.body?.includes("Family House") && evidence.error?.includes("bim-edit-world"),"failure evidence does not establish Family House world stall");
  assert.ok(raw.endsWith("\n")); const original = raw.slice(0,-1).split("\n").map(line=>JSON.parse(line));
  assert.ok(original.length > 0 && original.at(-1).kind !== "capture-end","expected the documented pre-footer capture");
  const normalized = original.map(row=>row.kind === "actor-open" ? {...row,value:{...row.value,component:null,guestTrace:false}} : row);
  assert.equal(JSON.stringify(envelope.records),JSON.stringify(normalized),"normalized calls differ from raw capture");
  assert.equal(envelope.publication.receipt.schema, "semio.plugin.component-receipt/v1"); assert.equal(envelope.publication.receipt.pluginId, "bim");
  assert.match(envelope.publication.receipt.wasmSha256, /^[0-9a-f]{64}$/u); assert.match(envelope.publication.bridgeSha256, /^[0-9a-f]{64}$/u);
  assert.ok(Array.isArray(envelope.records) && envelope.records.length > 0);
  return parseRecords(envelope.records, {kind:envelope.kind, publication:envelope.publication, assumptions:envelope.assumptions});
}
