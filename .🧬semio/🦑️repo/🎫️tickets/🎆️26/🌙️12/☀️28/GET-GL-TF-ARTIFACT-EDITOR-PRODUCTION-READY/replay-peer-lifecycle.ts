import assert from "node:assert/strict";
import { resolve } from "node:path";
const { encodeReplayCommandBody, decodeReplayCommandBody, encodeReplayReplyBody, decodeReplayReplyBody, assertReplayReplyMatches } = await import(resolve("🧰️framework/🔨️modules/🧾️app-channel/📜️replay-coverage-wire/🟦️.ts"));
const candidateId = process.argv[2] ?? "m18";
const { encodeBackboneMessage } = await import(resolve("🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts"));
const validFrame = encodeBackboneMessage({ kind: "mutations", envelopes: new Uint8Array(70000).fill(7) });
let path = resolve("🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/client.ts");
if (candidateId !== "live") {
  const source = await Bun.file(resolve(`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated/g1-${candidateId}-replay-client.json`)).text();
  const row = JSON.parse(source.split("\n").find(line => line.startsWith("{"))!).result.rows[0];
  const candidate = Buffer.from(row.base64, "base64").toString("utf8").replace(/(from\s*["'])(\.[^"']+)/g, (_match: string, prefix: string, relative: string) => prefix + resolve("🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage", relative));
  const bundle = await Bun.build({ entrypoints: ["candidate"], target: "bun", plugins: [{ name: "candidate", setup(builder) { builder.onResolve({ filter: /^candidate$/ }, () => ({ path: "client", namespace: "candidate" })); builder.onResolve({ filter: /^\./, namespace: "candidate" }, args => ({ path: resolve("🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage", args.path) })); builder.onLoad({ filter: /.*/, namespace: "candidate" }, () => ({ loader: "ts", contents: candidate, resolveDir: resolve("🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage") })); } }] });
  assert.ok(bundle.success, bundle.logs.join("\n"));
  path = resolve(`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated/replay-client-peer-${candidateId}.mjs`);
  await Bun.write(path, await bundle.outputs[0]!.text());
}
const { ReplayCoverageClient } = await import(path);
async function scenario(holdKind?: string, wrongBegin = false) {
 let seq = 0, operation = 0n, open = false, cancelled = false, release!: () => void, entered!: () => void;
 const gate = new Promise<void>(resolve => { release = resolve; }), arrived = new Promise<void>(resolve => { entered = resolve; });
 const actions: string[] = [], sizes: number[] = [];
 const ledger = { nextSeq: () => ++seq, async send(envelope: any) {
   const { seq, action } = envelope.ReplayCoverage;
   const request: any = decodeReplayCommandBody(encodeReplayCommandBody(action)); actions.push(request.kind);
   if (request.kind === "begin") { operation = wrongBegin ? seq + 1n : seq; open = true; }
   if (request.kind === "append") sizes.push(request.chunk.length);
   if (request.kind === "cancel") cancelled = true;
   if (request.kind === holdKind) { entered(); await gate; }
   const scope = { operation, generation: 1n };
   let reply: any = { kind: request.kind, ...scope };
   if (request.kind === "append") reply.acceptedBytes = request.chunk.length;
   if (request.kind === "poll") Object.assign(reply, { state: cancelled ? "cancelled" : "ready", completed: 1n, total: 1n });
   if (request.kind === "read") Object.assign(reply, { offset: request.offset, indices: [0], done: true });
   if (request.kind === "acknowledge") open = false;
   reply = decodeReplayReplyBody(encodeReplayReplyBody(reply));
   if (!(wrongBegin && request.kind === "begin")) assertReplayReplyMatches({ ...request, seq }, { ...reply, seq }, 1);
   return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
 } };
 const client = new ReplayCoverageClient(ledger, 7, "fixture"), abort = new AbortController();
 const result = client.read("fixture", 1, [validFrame], abort.signal);
 if (holdKind) { await arrived; abort.abort(); release(); await assert.rejects(result, (error: Error) => error.name === "AbortError"); assert.deepEqual(actions.slice(-3), ["cancel", "poll", "acknowledge"]); }
 else if (wrongBegin) { await assert.rejects(result, /operation mismatch/); }
 else { assert.deepEqual(await result, [0]); assert.deepEqual(actions, ["begin", "append", "append", "seal", "poll", "read", "acknowledge"]); assert.deepEqual(sizes, [65536, validFrame.length - 65536]); }
 if (!wrongBegin) assert.equal(open, false);
}
await scenario(); await scenario("begin"); await scenario("append"); await scenario(undefined, true);
console.log("peer: valid and two cancellation scenarios passed; mismatched begin refused.");

const part = new Uint8Array(43); part.set([0x80, 0, 0x47, 1]); new DataView(part.buffer).setUint32(36, 1, true); part[42] = 9;
const atomicFrame = encodeBackboneMessage({ kind: "mutations", envelopes: part });
const { documentBackboneIsAtomicPartV1 } = await import(resolve("🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts"));
assert.equal(documentBackboneIsAtomicPartV1(atomicFrame), true);
let atomicSeq = 0, atomicOperation = 0n; const atomicActions: string[] = [];
const atomicLedger = { nextSeq: () => ++atomicSeq, async send(envelope: any) {
 const { seq, action } = envelope.ReplayCoverage; const req: any = decodeReplayCommandBody(encodeReplayCommandBody(action)); atomicActions.push(req.kind);
 if (req.kind === "begin") atomicOperation = seq;
 let reply: any = { kind: req.kind, operation: atomicOperation, generation: 1n };
 if (req.kind === "append") reply.acceptedBytes = req.chunk.length;
 if (req.kind === "poll") Object.assign(reply, { state: "ready", completed: 1n, total: 1n });
 if (req.kind === "read") Object.assign(reply, { offset: req.offset, indices: [0], done: true });
 reply = decodeReplayReplyBody(encodeReplayReplyBody(reply)); assertReplayReplyMatches({ ...req, seq }, { ...reply, seq }, 1);
 return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
} };
const atomicResult = await new ReplayCoverageClient(atomicLedger, 7, "fixture").read("fixture", 1, [atomicFrame]);
if (candidateId === "m18" || candidateId === "live") { assert.deepEqual(atomicResult, []); assert.deepEqual(atomicActions, []); }
else { assert.deepEqual(atomicResult, [0]); assert.ok(atomicActions.includes("append")); }
console.log(candidateId + ": real atomic part " + (atomicActions.length ? "submitted as ordinary" : "excluded"));
