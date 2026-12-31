import { test, expect } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema.json" with { type: "json" };
import vectors from "./🧫️vectors.json" with { type: "json" };
import { SharedRequestActivation } from "./🟦️.ts";

test("shared activation fixture satisfies its schema", () => { expect(new Ajv({ strict: true }).validate(schema, vectors)).toBe(true); });

for (const row of vectors) test(row.id, async () => {
  const deferred = Promise.withResolvers<string>();
  let starts = 0, cancels = 0;
  const activation = new SharedRequestActivation(() => { starts++; return deferred.promise; }, () => { cancels++; });
  const controllers = Array.from({ length: row.waiters }, () => new AbortController());
  const results = controllers.map(controller => activation.ensure(controller.signal).then(() => "ready", () => controller.signal.aborted ? "aborted" : "failed"));
  for (const index of row.abort) controllers[index]!.abort();
  if (row.settle === "success") deferred.resolve("actor"); else deferred.reject(new Error("failed"));
  expect(await Promise.all(results)).toEqual(row.outcomes);
  expect(starts).toBe(1);
  expect(cancels).toBe(row.cancels);
});

test("ready actor survives later invocation cancellation", async () => {
  let cancels = 0;
  const activation = new SharedRequestActivation(async () => "actor", () => { cancels++; });
  const first = new AbortController();
  expect(await activation.ensure(first.signal)).toBe("actor");
  first.abort();
  const second = new AbortController();
  expect(await activation.ensure(second.signal)).toBe("actor");
  second.abort();
  expect(cancels).toBe(0);
});

test("a replacement waits for a cancelled generation to settle", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>();
  let starts = 0, cancels = 0;
  const activation = new SharedRequestActivation(() => ++starts === 1 ? first.promise : second.promise, () => { cancels++; });
  const controller = new AbortController();
  const abandoned = activation.ensure(controller.signal).catch(() => "aborted");
  controller.abort();
  const replacement = activation.ensure();
  expect(starts).toBe(1);
  first.reject(new Error("cancelled"));
  await abandoned;
  await Promise.resolve();
  expect(starts).toBe(2);
  second.resolve("new");
  expect(await replacement).toBe("new");
  expect(cancels).toBe(1);
});


test("request actor connects claimant cancellation to the registry", async () => {
  const { createRequestActor } = await import("../🧱️elements/🔌️PluginRuntime/🪢️handle-scope/🟦️.ts");
  const gate = Promise.withResolvers<void>();
  let cancels = 0;
  const scope = { pluginId: "fixture", state: { disposing: false }, registry: { activate: () => gate.promise, cancel: () => { cancels++; gate.reject(new Error("cancelled")); } } };
  const actor = createRequestActor(scope as never);
  const a = new AbortController(), b = new AbortController();
  const first = actor.ensureRequestActor(a.signal).catch(() => "aborted");
  const second = actor.ensureRequestActor(b.signal).catch(() => "aborted");
  a.abort();
  expect(cancels).toBe(0);
  b.abort();
  expect(cancels).toBe(1);
  expect(await Promise.all([first, second])).toEqual(["aborted", "aborted"]);
  await actor.retireRequestActor();
});


test("instance retirement cancels only its own outstanding invocation claims", async () => {
  const { InvocationCancellationScope } = await import("./🟦️.ts");
  const scope = new InvocationCancellationScope();
  const first = scope.begin(1), same = scope.begin(1), sibling = scope.begin(2);
  first.finish();
  expect(scope.abort(1)).toBe(1);
  expect([first.signal.aborted, same.signal.aborted, sibling.signal.aborted]).toEqual([false, true, false]);
  expect(scope.abort(1)).toBe(0);
  sibling.finish();
  expect(scope.abort(2)).toBe(0);
});


test("WGPU extension dispatch retires only the requesting instance", async () => {
  const { createRequestActor } = await import("../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts");
  const { loadedWgpuHandles } = await import("../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts");
  const { isCapturedRequest } = await import("./🟦️.ts");
  const signals = new Map<number, AbortSignal>(), retired = new Set<number>(), trusted: boolean[] = [];
  const extension = { invoke: (_capability: string, _request: string, context: { originInstanceId: number; signal: AbortSignal }) => new Promise<Uint8Array>((resolve, reject) => {
    signals.set(context.originInstanceId, context.signal); trusted.push(isCapturedRequest(context.signal));
    context.signal.addEventListener("abort", () => reject(new Error("cancelled")), { once: true });
    if (context.originInstanceId === 2) context.signal.addEventListener("abort", () => resolve(new Uint8Array()), { once: true });
  }) };
  loadedWgpuHandles.set("claim-fixture", extension as never);
  const actor = createRequestActor({ state: { disposing: false } as never, pluginId: "requester", requestActorId: "requester#request", registry: {} as never, captureExtensionCompletion: (instanceId: number) => ({ assertActive() { if (retired.has(instanceId)) throw new Error("retired"); }, complete: async () => ({} as never) }) as never });
  try {
    const first = actor.dispatchInvokeExtension(1, "claim-fixture", "lookup", "{}", 1n).catch(error => error.message);
    const sibling = actor.dispatchInvokeExtension(2, "claim-fixture", "lookup", "{}", 2n).catch(error => error.message);
    expect(signals.size).toBe(2);
    expect(trusted).toEqual([true, true]);
    retired.add(1);
    actor.retireInvocations(1);
    expect(await first).toBe("retired");
    expect(signals.get(2)!.aborted).toBe(false);
    retired.add(2);
    actor.retireInvocations(2);
    expect(await sibling).toBe("retired");
  } finally { loadedWgpuHandles.delete("claim-fixture"); }
});


test("React requester destruction aborts only its own pending extension", async () => {
  const runtime = await import("../🧱️elements/🔌️PluginRuntime/🟦️.tsx");
  const { createCompletionPublicationHelpers } = await import("../🧪️tests/📬️extension-invocation-wire/🛠️requester-helper/🟦️.tsx");
  const { beginCancellableExtensionRequest } = await import("../🧱️elements/🛠️ShellHelpers/🛑️extension-io/🟦️.ts");
  const { withRequester } = createCompletionPublicationHelpers(runtime.pluginRuntimeTestDependenciesV1() as never);
  await withRequester(async () => ({ uiPatches: [], effects: [], nextWake: null, status: { tag: "idle" } }), async (handle, instance) => {
    const owned = beginCancellableExtensionRequest(`extension-requester:${instance}`), sibling = beginCancellableExtensionRequest(`extension-requester:${instance + 1}`);
    try { await handle.destroyApp(instance); expect(owned.signal.aborted).toBe(true); expect(sibling.signal.aborted).toBe(false); }
    finally { owned.finish(); sibling.finish(); }
  });
});


test("WGPU pending request actor keeps a sibling claimant until the last cancels", async () => {
  const { createRequestActor } = await import("../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts");
  const gate = Promise.withResolvers<void>();
  let starts = 0, cancels = 0;
  const actor = createRequestActor({ state: { disposing: false } as never, pluginId: "fixture", requestActorId: "fixture#request", registry: { activate: () => { starts++; return gate.promise; }, cancel: () => { cancels++; gate.reject(new Error("cancelled")); } } as never, captureExtensionCompletion: (() => { throw new Error("unused"); }) as never });
  const a = new AbortController(), b = new AbortController();
  const first = actor.invoke("lookup", "{}", { signal: a.signal }).catch(error => error.fault?.code);
  const second = actor.invoke("lookup", "{}", { signal: b.signal }).catch(error => error.fault?.code);
  a.abort();
  expect(cancels).toBe(0);
  b.abort();
  expect(cancels).toBe(1);
  expect(await Promise.all([first, second])).toEqual(["extension.request-cancelled", "extension.request-cancelled"]);
  expect(starts).toBe(1);
  await actor.retireRequestActor();
});


test("a normal claimant downgrades a pending deferred generation without replaying requests", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), modes: string[] = [];
  let cancels = 0;
  const activation = new SharedRequestActivation<string, undefined>((_argument, mode) => { modes.push(mode); return modes.length === 1 ? first.promise : second.promise; }, () => { cancels++; first.reject(new Error("superseded")); });
  const deferred = activation.ensure(undefined, undefined, "deferred");
  const required = activation.ensure(undefined, undefined, "normal");
  expect(cancels).toBe(1);
  while (modes.length < 2) await Promise.resolve();
  expect(modes).toEqual(["deferred", "normal"]);
  second.resolve("shared actor");
  expect(await Promise.all([deferred, required])).toEqual(["shared actor", "shared actor"]);
});


test("deferred authority belongs only to a currently held captured request", async () => {
  const { trustCapturedRequest, isCapturedRequest } = await import("./🟦️.ts");
  const signal = new AbortController().signal;
  expect(isCapturedRequest(signal)).toBe(false);
  const release = trustCapturedRequest(signal);
  expect(isCapturedRequest(signal)).toBe(true);
  release();
  expect(isCapturedRequest(signal)).toBe(false);
});


test("React captured extension dispatch grants authority only for its live invocation", async () => {
  const { runInvokeExtensionEffect } = await import("../🧱️elements/🏛️ShellHost/🔌️extension-runtime/🟦️.ts");
  const { isCapturedRequest } = await import("./🟦️.ts");
  let signal: AbortSignal | undefined, trusted = false;
  const requesting = { handle: { pluginId: "requester", captureExtensionCompletion: (instanceId: number, req: bigint) => ({ instanceId, req, assertActive() {}, complete: async () => ({}) }) } };
  const extension = { handle: { invoke: async (_capability: string, _request: string, context: { signal: AbortSignal }) => { signal = context.signal; trusted = isCapturedRequest(signal); return new Uint8Array(); } } };
  await runInvokeExtensionEffect(requesting as never, extension as never, 7, "fixture", "lookup", "{}", 1n);
  expect(trusted).toBe(true);
  expect(isCapturedRequest(signal)).toBe(false);
});


test("React captured extension failure releases its invocation authority", async () => {
  const { runInvokeExtensionEffect } = await import("../🧱️elements/🏛️ShellHost/🔌️extension-runtime/🟦️.ts");
  const { isCapturedRequest } = await import("./🟦️.ts");
  let signal: AbortSignal | undefined, trusted = false, deliveredFault = false;
  const requesting = { handle: { pluginId: "requester", captureExtensionCompletion: () => ({ instanceId: 7, req: 1n, assertActive() {}, complete: async (outcome: object) => { deliveredFault = "fault" in outcome; return {}; } }) } };
  const extension = { handle: { invoke: async (_capability: string, _request: string, context: { signal: AbortSignal }) => { signal = context.signal; trusted = isCapturedRequest(signal); throw new Error("failed"); } } };
  await runInvokeExtensionEffect(requesting as never, extension as never, 7, "fixture", "lookup", "{}", 1n);
  expect(trusted).toBe(true);
  expect(deliveredFault).toBe(true);
  expect(isCapturedRequest(signal)).toBe(false);
});

test("cancelled claimants do not rejoin a downgraded generation", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), modes: string[] = [], controller = new AbortController();
  let cancels = 0;
  const shared = new SharedRequestActivation<string, undefined>((_argument, mode) => { modes.push(mode); return modes.length === 1 ? first.promise : second.promise; }, () => { cancels++; });
  const old = shared.ensure(controller.signal, undefined, "deferred").catch(() => "aborted");
  const required = shared.ensure(undefined, undefined, "normal");
  controller.abort(); first.reject(new Error("superseded"));
  expect(await old).toBe("aborted");
  while (modes.length < 2) await Promise.resolve();
  second.resolve("new");
  expect(await required).toBe("new");
  expect(modes).toEqual(["deferred", "normal"]);
  expect(cancels).toBe(1);
});

test("an abandoned normal claimant does not force the replacement policy", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), modes: string[] = [], controller = new AbortController();
  const shared = new SharedRequestActivation<string, undefined>((_argument, mode) => { modes.push(mode); return modes.length === 1 ? first.promise : second.promise; }, () => {});
  const deferred = shared.ensure(undefined, undefined, "deferred");
  const normal = shared.ensure(controller.signal, undefined, "normal").catch(() => "aborted");
  controller.abort();
  expect(await normal).toBe("aborted");
  first.reject(new Error("superseded"));
  while (modes.length < 2) await Promise.resolve();
  second.resolve("deferred replacement");
  expect(await deferred).toBe("deferred replacement");
  expect(modes).toEqual(["deferred", "deferred"]);
});


test("string keyed cancellation reports claims and preserves the abort reason", async () => {
  const { InvocationCancellationScope } = await import("./🟦️.ts");
  const scope = new InvocationCancellationScope<string>();
  const first = scope.begin("owner"), sibling = scope.begin("sibling");
  expect(scope.count("owner")).toBe(1);
  expect(scope.abort("owner", "cancelled")).toBe(1);
  expect(first.signal.reason).toBe("cancelled");
  expect(scope.count("owner")).toBe(0);
  expect(sibling.signal.aborted).toBe(false);
  first.finish(); sibling.finish();
});
