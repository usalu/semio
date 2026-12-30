/** 🧪 The native folder request inside the existing browser actor-input pack, without opening a guest. */
import { test } from "node:test";
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const root = process.cwd();
const actor = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/📨️actor-input-wire/🟦️.ts")));
const packs = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🎁️packs/🟦️.ts")));
const folder = await import(pathToFileURL(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/📥️folder-load/🟦️.ts")));

test("existing actor-input codec preserves a bounded native folder begin", () => {
  const request = { key: { instance: 7, activation: 0n, lifetime: 0n, sequence: 1n }, action: { kind: "begin", seal: { bytes: 8764628, sha256: new Uint8Array(32).fill(85) }, document: "document-1", schema: "remodeling" } };
  const wire = folder.encodeFolderArchiveLoadRequestV1(request), actorInput = actor.createActorInputWireV1();
  const event = actorInput.event({ tag: "folder-archive-load", val: { instance: 7, request: wire } });
  const frame = { operation: "poll", events: [event], shape: { maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 } };
  const decoded = packs.decodePackValue(actorInput.encode(frame));
  assert.equal(decoded.events[0].tag, "folder-archive-load");
  assert.deepEqual(decoded.events[0].val.instance, { kind: "uint", value: 7n });
  assert.deepEqual(decoded.events[0].val.request, wire);
  const reply = new Uint8Array(54), view = new DataView(reply.buffer);
  reply.set(new TextEncoder().encode("SEMIOL1O")); reply.set(wire.subarray(8, 37), 8); reply[37] = 1; view.setBigUint64(38, 3n, true); view.setBigUint64(46, 5n, true);
  assert.deepEqual(folder.decodeFolderArchiveLoadReplyV1(request, reply), { kind: "admitted", activation: 3n, lifetime: 5n });
});
