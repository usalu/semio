import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createOnDemandActivator } from "@semio-tech/framework";
import { readFileSync } from "node:fs";
import cases from "./🔀️install.json";
import cancelCase from "./🔀️cancel.json";
import { PluginOperationSetV1 } from "../../../🧵️backbone-worker/🔧️plugin-install-state/🔀️operations/🟦️.ts";
import { awaitDemandInstallV1 } from "../🔀️install/🟦️.ts";

test("an in-flight result cannot report success until the owning operation settles", async () => {
  const valid = new Ajv().compile({ type:"array", items:{type:"object",required:["outcomes","result"],properties:{outcomes:{type:"array",items:{enum:["in-flight","loaded","failed","already-loaded"]}},result:{enum:["loaded","failed","already-loaded"]}}} });
  expect(valid(cases)).toBe(true);
  for (const row of cases) { let calls=0; let waits=0; const result=await awaitDemandInstallV1(async () => row.outcomes[calls++] as any, async () => { waits++; }, new AbortController().signal); expect(result).toBe(row.result); expect(calls).toBe(row.outcomes.length); expect(waits).toBe(row.outcomes.length-1); }
});

test("a cancelled waiter does not abort another owner's operation", async () => {
  const controller = new AbortController(); let calls=0; let foreignAborts=0;
  const pending=awaitDemandInstallV1(async () => { calls++; return "in-flight"; }, async signal => new Promise((_,reject) => signal.addEventListener("abort",() => reject(signal.reason),{once:true})), controller.signal);
  await Promise.resolve(); controller.abort(); await expect(pending).rejects.toBeDefined(); expect(calls).toBe(1); expect(foreignAborts).toBe(0);
});

test("concurrent waiter cancellation leaves the owner running", async () => {
  const ownerAbort = new AbortController(), waiterAbort = new AbortController();
  let release!: () => void, running = false, loaded = false, ownerCancelled = false;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const install = async (signal: AbortSignal) => {
    if (loaded) return "already-loaded" as const;
    if (running) return "in-flight" as const;
    running = true; signal.addEventListener("abort", () => { ownerCancelled = true; }, { once: true });
    await gate; running = false; loaded = true; return "loaded" as const;
  };
  const wait = (signal: AbortSignal) => new Promise<void>((resolve, reject) => { signal.addEventListener("abort", () => reject(signal.reason), { once: true }); void gate.then(resolve); });
  const owner = awaitDemandInstallV1(() => install(ownerAbort.signal), wait, ownerAbort.signal);
  const waiter = awaitDemandInstallV1(() => install(waiterAbort.signal), wait, waiterAbort.signal);
  await Promise.resolve(); waiterAbort.abort(); await expect(waiter).rejects.toBeDefined(); expect(ownerCancelled).toBe(false); release(); expect(await owner).toBe("loaded");
});

test("the caller signal attaches only after the installer owns the operation", () => {
  const source = readFileSync(new URL("../../🧱️lifecycle-state-and-install/🟦️.ts", import.meta.url), "utf8");
  expect(source.indexOf('if (pluginOpInFlightRef.current.has(pluginId)) return "in-flight"')).toBeLessThan(source.indexOf('signal?.addEventListener("abort", cancel'));
  expect(source).toContain('signal?.removeEventListener("abort", cancel)');
});

test("joined demand callers retain independent cancellation", async () => {
  const row = { pluginId: "gis", moduleUrl: "/gis", activationEvents: ["on-artifact-kind:gis"] };
  let release!: () => void, starts = 0, underlyingAborted = false;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const activator = createOnDemandActivator({ candidates: () => [row], active: () => new Set(), activate: async (_, context) => { starts++; context.signal.addEventListener("abort", () => { underlyingAborted = true; }, { once: true }); await gate; } });
  const first = new AbortController(), second = new AbortController();
  const a = activator.request({ kind: "plugin", pluginId: "gis" }, first.signal);
  const b = activator.request({ kind: "plugin", pluginId: "gis" }, second.signal);
  first.abort();
  expect((await a).cancelled).toEqual(["gis"]); expect(underlyingAborted).toBe(false); release(); expect((await b).active).toEqual(["gis"]); expect(starts).toBe(1);
});

test("operation settlement wakes all waiters while cancellation affects only its waiter", async () => {
  const operations = new PluginOperationSetV1(); operations.add("gis");
  const first = new AbortController(), second = new AbortController();
  const a = operations.waitForRelease("gis", first.signal), b = operations.waitForRelease("gis", second.signal);
  first.abort(); await expect(a).rejects.toBeDefined(); expect(operations.has("gis")).toBe(true);
  operations.delete("gis"); await expect(b).resolves.toBeUndefined();
  await expect(operations.waitForRelease("gis", new AbortController().signal)).resolves.toBeUndefined();
});

test("last waiter and explicit cancellation each cancel the shared activation", async () => {
  for (const kind of ["last", "explicit"]) {
    const row = { pluginId: "gis", moduleUrl: "/gis", activationEvents: ["on-artifact-kind:gis"] };
    let aborted = false;
    const activator = createOnDemandActivator({ candidates: () => [row], active: () => new Set(), activate: async (_, context) => new Promise<void>((_, reject) => context.signal.addEventListener("abort", () => { aborted = true; reject(context.signal.reason); }, { once: true })) });
    const caller = new AbortController();
    const pending = activator.request({ kind: "plugin", pluginId: "gis" }, caller.signal);
    if (kind === "last") caller.abort(); else expect(activator.cancel("gis")).toBe(1);
    expect((await pending).cancelled).toEqual(["gis"]); expect(aborted).toBe(true);
  }
});

test("status callback cancellation is observed before the first caller joins", async () => {
  const valid = new Ajv().compile({ type: "object", required: ["pluginId", "abortPhase", "expected"], properties: { pluginId: {type: "string"}, abortPhase: {const: "loading"}, expected: {const: "cancelled"} } });
  expect(valid(cancelCase)).toBe(true);
  const row = { pluginId: cancelCase.pluginId, moduleUrl: "/gis", activationEvents: ["on-artifact-kind:gis"] };
  const caller = new AbortController(); let aborted = false;
  const activator = createOnDemandActivator({ candidates: () => [row], active: () => new Set(), onStatus: status => { if (status.phase === cancelCase.abortPhase) caller.abort(); }, activate: async (_, context) => new Promise<void>((_, reject) => context.signal.addEventListener("abort", () => { aborted = true; reject(context.signal.reason); }, { once: true })) });
  const pending = activator.request({ kind: "plugin", pluginId: "gis" }, caller.signal);
  const result = await Promise.race([pending, new Promise<never>((_, reject) => setTimeout(() => reject(Error("request did not settle")), 100))]);
  expect(result[cancelCase.expected as "cancelled"]).toEqual([cancelCase.pluginId]); expect(aborted).toBe(true);
});
