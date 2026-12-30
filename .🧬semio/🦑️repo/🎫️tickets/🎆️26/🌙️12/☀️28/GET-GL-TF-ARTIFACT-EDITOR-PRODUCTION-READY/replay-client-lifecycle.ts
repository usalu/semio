import assert from "node:assert/strict";
import { resolve } from "node:path";
const { encodeReplayCommandBody, decodeReplayCommandBody, encodeReplayReplyBody, decodeReplayReplyBody, assertReplayReplyMatches } = await import(resolve("🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts"));
const source = await Bun.file(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated/g1-m22-replay-client.json")).text();
const row = JSON.parse(source.split("\n").find(line => line.startsWith("{"))!).result.rows[0];
const candidate = Buffer.from(row.base64, "base64").toString("utf8");
const bundle = await Bun.build({ entrypoints: ["candidate"], target: "browser", plugins: [{ name: "candidate", setup(builder) { builder.onResolve({ filter: /^candidate$/ }, () => ({ path: "client", namespace: "candidate" })); builder.onLoad({ filter: /.*/, namespace: "candidate" }, () => ({ loader: "ts", contents: candidate })); } }] });
assert.ok(bundle.success, bundle.logs.join("\n"));
const path = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated/replay-client-oracle.mjs");
await Bun.write(path, await bundle.outputs[0]!.text());
const { ReplayCoverageClient } = await import(path);
async function scenario(holdKind?: string, wrongBegin = false) {
 let seq = 0, operation = 0n, open = false, release!: () => void, entered!: () => void;
 const gate = new Promise<void>(resolve => { release = resolve; }), arrived = new Promise<void>(resolve => { entered = resolve; });
 const actions: string[] = [], sizes: number[] = [];
 const ledger = { nextSeq: () => ++seq, async send(envelope: any) {
   const { seq, action } = envelope.ReplayCoverage;
   const request: any = decodeReplayCommandBody(encodeReplayCommandBody(action)); actions.push(request.kind);
   if (request.kind === "begin") { operation = wrongBegin ? seq + 1n : seq; open = true; }
   if (request.kind === "append") sizes.push(request.chunk.length);
   if (request.kind === holdKind) { entered(); await gate; }
   const scope = { operation, generation: 1n };
   let reply: any = { kind: request.kind, ...scope };
   if (request.kind === "append") reply.acceptedBytes = request.chunk.length;
   if (request.kind === "poll") Object.assign(reply, { state: "ready", completed: 1n, total: 1n });
   if (request.kind === "read") Object.assign(reply, { offset: request.offset, indices: [0], done: true });
   if (request.kind === "acknowledge") open = false;
   reply = decodeReplayReplyBody(encodeReplayReplyBody(reply));
   if (!(wrongBegin && request.kind === "begin")) assertReplayReplyMatches({ ...request, seq }, { ...reply, seq }, 1);
   return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
 } };
 const client = new ReplayCoverageClient(ledger, 7, "fixture"), abort = new AbortController();
 const result = client.read("fixture", 1, [new Uint8Array(70_000).fill(7)], abort.signal);
 if (holdKind) { await arrived; abort.abort(); release(); await assert.rejects(result, (error: Error) => error.name === "AbortError"); assert.deepEqual(actions.slice(-2), ["cancel", "acknowledge"]); }
 else { assert.deepEqual(await result, [0]); assert.deepEqual(actions, ["begin", "append", "append", "seal", "poll", "read", "acknowledge"]); assert.deepEqual(sizes, [65536, 4464]); }
 assert.equal(open, false);
}
await scenario(); await scenario("begin"); await scenario("append"); await scenario(undefined, true);
console.log("m22: 3 normal/cancellation cases passed; client accepted a codec-valid mismatched begin operation.");
