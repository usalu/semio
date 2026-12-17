/** 🧪 Exercises the staged ingress capture against actual typed-operation wire decoding. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const { typedOperationResult, TYPED_OPERATION_PAGE_MAGIC } = await import(resolve("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts"));
const staged = resolve(".cache/rt1/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts");
const source = readFileSync(staged, "utf8");
const start = source.indexOf("export class OwnedTerminalPageCaptureV1"), end = source.indexOf("/** 🪪️ Binds", start);
assert(start >= 0 && end > start);
const snippet = source.slice(start, end).replace("export class", "class") + "\nreturn OwnedTerminalPageCaptureV1;";
const Capture = new Function(new Bun.Transpiler({ loader: "ts" }).transformSync(snippet))();
const expected = { receiver: 7, operation: 912345678901234n, generation: 18n, sequence: 3, attempt: 2 };
function wire(token, lane = 10, payload = new Uint8Array([0x61, 0x62, 0x63])) {
 const bytes = new Uint8Array(TYPED_OPERATION_PAGE_MAGIC.length + 30 + payload.length);
 bytes.set(TYPED_OPERATION_PAGE_MAGIC);
 const h = new DataView(bytes.buffer, TYPED_OPERATION_PAGE_MAGIC.length, 30);
 h.setUint32(0, token.receiver, true); h.setBigUint64(4, token.operation, true); h.setBigUint64(12, token.generation, true);
 h.setUint32(20, token.sequence, true); h.setUint8(24, token.attempt); h.setUint8(25, lane); h.setUint32(26, payload.length, true);
 bytes.set(payload, TYPED_OPERATION_PAGE_MAGIC.length + 30);
 return { tag: "send-message", val: { target: { tag: "shell", val: token.receiver }, payload: bytes } };
}
const page = typedOperationResult(wire(expected)); assert(page);
const capture = new Capture(expected), copy = capture.capture(page);
assert.deepEqual([...copy], [97, 98, 99]);
page.payload[0] = 0; assert.equal(copy[0], 97);
assert.throws(() => capture.capture(page), /owner mismatch/);
for (const [field, value] of Object.entries({ receiver: 8, operation: 8n, generation: 19n, sequence: 4, attempt: 3 })) {
 const wrong = typedOperationResult(wire({ ...expected, [field]: value })); assert(wrong);
 assert.throws(() => new Capture(expected).capture(wrong), /owner mismatch/, field);
}
const wrongLane = typedOperationResult(wire(expected, 11)); assert(wrongLane);
assert.throws(() => new Capture(expected).capture(wrongLane), /owner mismatch/);
assert.throws(() => typedOperationResult(wire(expected, 10, new Uint8Array(4097))));
console.log("PASS staged owner capture, decoded pages, mismatch/replay/copy/limits");
