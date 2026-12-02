import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { produce } from "immer";
import { ShardRequestTransport } from "../../📬️request-transport/🟦️.ts";
export async function checkSuccessionTransport(): Promise<number> {
const fixture = JSON.parse(await readFile(new URL("./succession.json", import.meta.url), "utf8"));
const valid = new Ajv().compile({ type: "object", required: ["cases"], properties: { cases: { type: "array", items: { type: "object", required: ["id", "owner", "accepted"], properties: { id: { type: "string" }, owner: { enum: ["active", "closing"] }, accepted: { type: "boolean" }, match: { type: "boolean" }, actor: { type: "string" }, activation: { type: "number" }, operation: { type: "number" }, generation: { type: "number" }, worker: { type: "number" }, replacement: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false });
assert(valid(fixture));
for (const row of fixture.cases) {
 const sent: any[][] = [[], []]; const workers = sent.map(messages => ({ onmessage: null as any, onerror: null as any, onmessageerror: null as any, postMessage: (value: unknown) => messages.push(value), terminate() {} })); let created = 0; const admission = { operation: 7n, generation: 1n }; const calls: unknown[] = [];
 const state: any = { createWorker: () => workers[created++], now: () => 0, shards: [], actorActivations: new Map(), originalClosures: new Map(), originalWorkStock: { succeed: async (value: unknown) => { calls.push(value); return admission; } } };
 const hub: any = { state, watchdog: { noteLiveness() {} } }; const transport = new ShardRequestTransport(hub); const slot = transport.spawnShard(0), other = transport.spawnShard(1); state.shards.push(slot, other);
 const owner = { slot, actorId: "actor", generation: 1n, originalAdmission: admission }; (row.owner === "active" ? state.actorActivations : state.originalClosures).set(row.owner === "active" ? "actor" : 7n, owner);
 if (row.replacement) state.actorActivations.set("actor", { ...owner, generation: 2n, originalAdmission: { operation: 9n, generation: 1n } });
 const message = { kind: "original-succession-request", request: 1n, actorId: row.actor ?? "actor", activationGeneration: BigInt(row.activation ?? 1), operation: BigInt(row.operation ?? 7), generation: BigInt(row.generation ?? 1) };
 workers[row.worker ?? 0].onmessage({ data: message }); await Promise.resolve(); await Promise.resolve();
 const reply = sent[row.worker ?? 0].at(-1); const actual = { accepted: reply?.admission === admission, calls: calls.length }; const expected = produce({ accepted: false, calls: 0 }, draft => { if (row.accepted) { draft.accepted = true; draft.calls = 1; } });
 assert.deepEqual(actual, expected, row.id); if (row.accepted) assert.equal(calls[0], admission);
}
return fixture.cases.length;
}
