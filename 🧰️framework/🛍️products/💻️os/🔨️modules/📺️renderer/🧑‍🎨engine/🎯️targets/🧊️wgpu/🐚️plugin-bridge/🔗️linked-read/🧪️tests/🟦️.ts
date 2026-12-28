import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { registerLinkedArtifactSource } from "../../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";
import { createWgpuLinkedReadsV1, offerWgpuLinkedRead, wgpuLinkedProgramsV1 } from "../🟦️.ts";
import { createExtensionCompletion } from "../../🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts";
import { serializeWgpuActorCall } from "../../🧵️shard-and-actor-calls/🟦️.ts";

const effect = { tag: "link-resolve", val: { req: BigInt(fixture.request), link: new TextEncoder().encode(JSON.stringify(fixture.link)) } };
const settle = () => new Promise(resolve => setTimeout(resolve, 20));

test("the admitted instance receives the real shared server answer exactly once", async () => {
  expect(new Ajv().compile({ type: "object", required: ["plugin", "app", "instance", "request", "link", "answer"], properties: { plugin: { type: "string" }, app: { type: "string" }, instance: { type: "integer" }, request: { type: "string" }, link: { type: "object" }, answer: { type: "array", items: { type: "integer", minimum: 0, maximum: 255 } } } })(fixture)).toBe(true);
  const completed: unknown[] = [], published: unknown[] = [], reports: unknown[] = [];
  const release = registerLinkedArtifactSource({ read: async () => Uint8Array.from(fixture.answer) });
  const owner = createWgpuLinkedReadsV1(fixture.plugin, { capture: (id, req) => ({ complete: async outcome => { completed.push({ id, req, outcome }); return "response"; } }), publish: (id, response) => published.push({ id, response }), report: (_, error) => reports.push(error) });
  try {
    owner.admit(fixture.instance, fixture.plugin, fixture.app);
    expect(offerWgpuLinkedRead(fixture.instance, effect)).toBe(true);
    expect(offerWgpuLinkedRead(fixture.instance, effect)).toBe(true);
    await settle();
    expect(completed).toEqual([{ id: fixture.instance, req: BigInt(fixture.request), outcome: { ok: Uint8Array.from(fixture.answer) } }]);
    expect(published).toEqual([{ id: fixture.instance, response: "response" }]); expect(reports).toEqual([]);
  } finally { owner.dispose(); release(); }
});

test("retirement cancels a pending source and prevents its completion", async () => {
  let aborted = false, completed = 0;
  const release = registerLinkedArtifactSource({ read: async (_, signal) => new Promise((_, reject) => signal.addEventListener("abort", () => { aborted = true; reject(Error("cancelled")); }, { once: true })) });
  const owner = createWgpuLinkedReadsV1(fixture.plugin, { capture: () => ({ complete: async () => { completed++; } }), publish: () => {}, report: () => {} });
  try { owner.admit(fixture.instance, fixture.plugin, fixture.app); offerWgpuLinkedRead(fixture.instance, effect); await settle(); owner.retire(fixture.instance); await settle(); expect(aborted).toBe(true); expect(completed).toBe(0); }
  finally { owner.dispose(); release(); }
});

test("unadmitted instances cannot reach the source or completion door", async () => {
  let reads = 0;
  const release = registerLinkedArtifactSource({ read: async () => { reads++; return new Uint8Array(); } });
  try { expect(offerWgpuLinkedRead(fixture.instance, effect)).toBe(true); await settle(); expect(reads).toBe(0); expect(offerWgpuLinkedRead(fixture.instance, { tag: "other" })).toBe(false); }
  finally { release(); }
});

test("retiring one instance leaves another instance and owner intact", async () => {
  const completed: number[] = [];
  const release = registerLinkedArtifactSource({ read: async () => Uint8Array.from(fixture.answer) });
  const port = { capture: (id: number) => ({ complete: async () => { completed.push(id); } }), publish: () => {}, report: () => {} };
  const first = createWgpuLinkedReadsV1(fixture.plugin, port), second = createWgpuLinkedReadsV1("other", port);
  try {
    first.admit(fixture.instance, fixture.plugin, fixture.app);
    second.admit(fixture.instance + 1, "other", fixture.app);
    expect(() => second.admit(fixture.instance, "other", fixture.app)).toThrow();
    first.retire(fixture.instance);
    offerWgpuLinkedRead(fixture.instance, effect); offerWgpuLinkedRead(fixture.instance + 1, effect);
    await settle(); expect(completed).toEqual([fixture.instance + 1]);
  } finally { first.dispose(); second.dispose(); release(); }
});

test("a completion queued before retirement rechecks the owner before its turn", async () => {
  const actor = "linked-read-retired-queue-test";
  let release!: () => void, alive = true, reachedRoute = false;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const holding = serializeWgpuActorCall(actor, async () => gate);
  const { captureExtensionCompletion } = createExtensionCompletion({
    requireActorId: () => { if (!alive) throw Error("retired"); return actor; },
    requireUiRoute: () => { reachedRoute = true; throw Error("route reached"); },
    executeFor: () => { throw Error("unexpected actor work"); },
    drainSpawnedJobs: async () => { throw Error("unexpected drain"); },
    turnOutcomes: { push: () => {} },
    drainTypedOperations: async () => {},
  } as never);
  const completion = captureExtensionCompletion(fixture.instance, BigInt(fixture.request)).complete({ ok: Uint8Array.from(fixture.answer) });
  alive = false; release(); await holding;
  await expect(completion).rejects.toThrow("retired"); expect(reachedRoute).toBe(false);
});

test("live program enumeration follows exact admitted owner retirement", () => {
  const port = { capture: () => ({ complete: async () => {} }), publish: () => {}, report: () => {} };
  const owner=createWgpuLinkedReadsV1(fixture.plugin,port);
  try {
    owner.admit(fixture.instance,fixture.plugin,fixture.app);
    expect(wgpuLinkedProgramsV1()).toContainEqual(fixture.program);
    owner.retire(fixture.instance);
    expect(wgpuLinkedProgramsV1()).not.toContainEqual(fixture.program);
  } finally { owner.dispose(); }
});
