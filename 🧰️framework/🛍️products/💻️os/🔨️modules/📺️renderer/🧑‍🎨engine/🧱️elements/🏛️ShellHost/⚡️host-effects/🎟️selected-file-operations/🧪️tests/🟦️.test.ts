import { expect, test } from "bun:test";
import { SelectedFileRegistryV1, selectedFileDispatchV1 } from "../🟦️.ts";

const tick = () => Promise.resolve();
test("selected-file completion accepts a string sync effect", async () => {
  const plugin = { subscribeOperationTerminals: () => () => {}, subscribeOperationCompletions: (_receiver: number, listener: (completion: unknown) => void) => { listener({ operation: 1n, requestedEffects: ["requestSync"] }); return () => {}; } };
  const owner = { plugin, session: { instanceId: 3 }, persistenceBindings: [{ kind: "folder" }] };
  const dispatch = selectedFileDispatchV1(new SelectedFileRegistryV1(), new Map([["file", owner]]) as never, plugin as never, 3, () => false, [{}, {}, async () => {}, () => false, () => ({})] as never);
  await expect(dispatch("open")).resolves.toBeUndefined();
});
test("early loads wait for admission; only exact operation and generation claims once", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; const owner = {};
  const lease = registry.begin(plugin, 3, owner, () => true); expect(lease).toBeDefined();
  let settled = false;
  const unrelated = registry.claim(plugin, 3, { instanceId: 3, operation: 9n, generation: 1n }).then(value => { settled = true; return value; });
  const selected = registry.claim(plugin, 3, { instanceId: 3, operation: 10n, generation: 7n });
  await tick(); expect(settled).toBe(false);
  lease!.admit({ operation: 10n, generation: 7n });
  expect(await unrelated).toBeUndefined(); expect(await selected).toBe(owner);
  expect(await registry.claim(plugin, 3, { instanceId: 3, operation: 10n, generation: 7n })).toBeUndefined();
});
test("retirement, generation mismatch and terminal without load cannot persist", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; let live = true;
  const lease = registry.begin(plugin, 2, {}, () => live)!; lease.admit({ operation: 10n, generation: 3n });
  await expect(registry.claim(plugin, 2, { instanceId: 2, operation: 10n, generation: 4n })).rejects.toThrow("selected-file.generation-mismatch");
  live = false; await expect(registry.claim(plugin, 2, { instanceId: 2, operation: 10n, generation: 3n })).rejects.toThrow("selected-file.owner-retired");
  lease.finish();
  const next = registry.begin(plugin, 2, {}, () => true)!; next.terminal(11n); next.admit({ operation: 11n, generation: 8n }); next.finish(); await tick();
  expect(registry.begin(plugin, 2, {}, () => true)).toBeDefined();
});
test("an operation that ended without completion, such as a cancelled one, never blocks the next picker", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {};
  for (const operation of [20n, 21n, 22n]) {
    const lease = registry.begin(plugin, 4, {}, () => true)!; expect(lease).toBeDefined(); let disposed = 0; lease.subscribe(() => { disposed += 1; });
    lease.admit({ operation, generation: 1n }); lease.finish(); await tick();
    lease.ended(99n); expect(registry.begin(plugin, 4, {}, () => true)).toBeUndefined();
    lease.ended(operation); const next = registry.begin(plugin, 4, {}, () => true)!; expect(next).toBeDefined(); expect(disposed).toBe(1);
    next.admit(undefined); next.finish();
  }
});
test("an ended operation keeps its slot while its load is announced", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; const owner = {}; const lease = registry.begin(plugin, 4, owner, () => true)!;
  lease.admit({ operation: 30n, generation: 2n }); lease.finish(); lease.ended(30n); lease.terminal(30n, true); await tick();
  expect(registry.begin(plugin, 4, {}, () => true)).toBeUndefined();
  expect(await registry.claim(plugin, 4, { instanceId: 4, operation: 30n, generation: 2n })).toBe(owner);
});
test("pending owners are bounded and unrelated plugins cannot claim", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; const lease = registry.begin(plugin, 1, {}, () => true)!;
  expect(registry.begin(plugin, 1, {}, () => true)).toBeUndefined();
  expect(await registry.claim({}, 1, { instanceId: 1, operation: 1n, generation: 1n })).toBeUndefined();
  lease.admit(undefined); lease.finish(); expect(registry.begin(plugin, 1, {}, () => true)).toBeDefined();
});

test("attached replacement commits after bind and never on load failure or supersession", async () => {
  const { DocumentAttachmentLaneV1, replaceAttachedDocumentV1 } = await import("../../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const events: string[] = []; let current = true; const lane = new DocumentAttachmentLaneV1(async () => { events.push("detach"); });
  const ports = { retired: undefined, load: async () => { events.push("load"); }, bind: async () => { events.push("bind"); }, onCommitted: async () => { events.push("save"); } };
  await replaceAttachedDocumentV1(lane, "owner", () => current, ports);
  expect(events).toEqual(["load", "bind", "save"]);
  events.length = 0;
  await expect(replaceAttachedDocumentV1(lane, "owner", () => current, { ...ports, load: async () => { events.push("load"); throw new Error("refused"); } })).rejects.toThrow("refused");
  expect(events).toEqual(["detach", "load", "bind"]);
  events.length = 0;
  await replaceAttachedDocumentV1(lane, "owner", () => current, { ...ports, load: async () => { events.push("load"); current = false; } });
  expect(events).toEqual(["detach", "load"]);
});

test("an interrupted pre-admission load does not wait for the command", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; const lease = registry.begin(plugin, 3, {}, () => true)!;
  const controller = new AbortController(); const waiting = registry.claim(plugin, 3, { instanceId: 3, operation: 4n, generation: 1n }, controller.signal);
  controller.abort(new Error("cancelled")); await expect(waiting).rejects.toThrow("cancelled"); lease.admit(undefined); lease.finish();
});
test("a retired slot refuses the old load before another owner is admitted", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; let live = true;
  const old = registry.begin(plugin, 5, {}, () => live)!; const waiting = registry.claim(plugin, 5, { instanceId: 5, operation: 4n, generation: 1n });
  live = false; expect(registry.begin(plugin, 5, {}, () => true)).toBeUndefined(); old.admit({ operation: 4n, generation: 1n }); await expect(waiting).rejects.toThrow("selected-file.owner-retired"); expect(registry.begin(plugin, 5, {}, () => true)).toBeDefined();
});

test("terminal delivery may precede its deferred load effect", async () => {
  const registry = new SelectedFileRegistryV1<object, object>(); const plugin = {}; const owner = {};
  const lease = registry.begin(plugin, 3, owner, () => true)!;
  lease.admit({ operation: 44n, generation: 9n }); lease.finish(); lease.terminal(44n, true);
  await tick(); await tick();
  expect(await registry.claim(plugin, 3, { instanceId: 3, operation: 44n, generation: 9n })).toBe(owner);
});

test("a failed bind never publishes a replacement", async () => {
  const { DocumentAttachmentLaneV1, replaceAttachedDocumentV1 } = await import("../../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const events: string[] = []; const lane = new DocumentAttachmentLaneV1(async () => { events.push("detach"); });
  await expect(replaceAttachedDocumentV1(lane, "owner", () => true, { retired: undefined, load: async () => { events.push("load"); }, bind: async () => { events.push("bind"); throw new Error("bind failed"); }, onCommitted: async () => { events.push("save"); } })).rejects.toThrow("bind failed");
  expect(events).toEqual(["load", "bind", "detach"]);
});

test("every file of a selection reaches an attached document: the next one waits for the one before", async () => {
  const listeners: ((completion: unknown) => void)[] = [], delivered: string[] = [];
  const plugin = {
    subscribeOperationCompletions: (_receiver: number, listener: (completion: unknown) => void) => (listeners.push(listener), () => {}),
    subscribeOperationTerminals: () => () => {},
    handleAction: async () => ({ output: {} }),
  };
  const owner = { plugin, session: { instanceId: 3 }, persistenceBindings: [{ kind: "folder" }] };
  const registry = new SelectedFileRegistryV1<never, never>();
  const busy = registry.begin(plugin as never, 3, owner as never, () => true)!;
  busy.admit({ operation: 1n, generation: 1n });
  busy.finish();
  const next = selectedFileDispatchV1(registry, new Map([["file", owner]]) as never, plugin as never, 3, () => true, [{}, {}, async () => {}, () => false, () => ({})] as never)("importFramePayload").then(() => delivered.push("second"));
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(delivered).toEqual([]);
  busy.terminal(1n);
  await next;
  expect(delivered).toEqual(["second"]);
});

test("a refused import says when another one is still running", async () => {
  const { selectedFileRefusalNoticeV1 } = await import("../🟦️.ts");
  expect(selectedFileRefusalNoticeV1(new Error("selected-file.admission-busy"))).toBe("import-busy");
  expect(selectedFileRefusalNoticeV1(new Error("selected-file.owner-retired"))).toBe("import-failed");
  expect(selectedFileRefusalNoticeV1("selected-file.admission-busy")).toBe("import-failed");
});
