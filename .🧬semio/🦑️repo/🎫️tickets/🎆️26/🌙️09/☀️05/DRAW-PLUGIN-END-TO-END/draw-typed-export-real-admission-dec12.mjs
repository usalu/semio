import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { strFromU8, unzipSync } from "fflate";
const workspace = process.cwd();
const archive = unzipSync(readFileSync(new URL("./🗑️generated/draw-typed-export-cancel-ownership-composed-dec12.zip", import.meta.url)));
const source = "🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🟦️.ts";
const stagedOnly = new RegExp("^" + RegExp.escape(join(workspace, source)) + "$");
Bun.plugin({ name: "draw-staged-admission", setup(builder) {
  builder.onLoad({filter: stagedOnly}, () => ({contents: strFromU8(archive["typed-export-worker/publication.ts"]), loader: "ts"}));
} });
const { decodeBrowserActorCommandPublicationV1: decode } = await import(join(workspace, source));
const { encodeAppFrame } = await import(join(workspace, "🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts"));
const { encodePackValue } = await import(join(workspace, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const plain = Uint8Array.of();
const ids = { operationId: "18446744073709551615", generation: "0" };
const packed = (value) => encodePackValue(value);
const frame = (output = ids, inverse = "operation:18446744073709551615:0", seq = 17, memberEdits) => encodeAppFrame({
  Invocation: {
    in_reply_to: seq, output: packed(output), diagnostics: plain, ui_scope: plain, history_patch: plain, messages: plain,
    mutations: packed([]), inverse_group: packed({ invocationId: inverse, mutations: [], inverseMutations: [], ...(memberEdits ? { memberEdits } : {}) }),
  },
});
assert.deepEqual(decode(frame(), 17, true).operationAdmission, { operation: 18446744073709551615n, generation: 0n });
assert.equal(decode(frame(), 17).operationAdmission, undefined);
assert.equal(decode(frame(ids, "operation:18446744073709551614:0"), 17, true).operationAdmission, undefined);
assert.equal(decode(frame({ ...ids, extra: true }), 17, true).operationAdmission, undefined);
assert.equal(decode(frame({ ...ids, operationId: "0" }, "operation:0:0"), 17, true).operationAdmission, undefined);
assert.equal(decode(frame({ ...ids, generation: "00" }, "operation:18446744073709551615:00"), 17, true).operationAdmission, undefined);
assert.equal(decode(frame({ ...ids, operationId: "18446744073709551616" }, "operation:18446744073709551616:0"), 17, true).operationAdmission, undefined);
assert.equal(decode(frame(ids, undefined, 17, [{ document: "other", editId: "edit" }]), 17, true).operationAdmission, undefined);
assert.equal(decode(frame(ids, undefined, 0), 17, true).kind, "completion");
assert.throws(() => decode(frame(ids, undefined, 19), 17, true), /foreign frame/u);
console.log("10 actual frame and pack codec admission checks");
