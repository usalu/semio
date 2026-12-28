import { expect, test } from "bun:test";
import cases from "./manual-suppression.cases.json";
import { ManualPluginSuppression, SuppressedPluginInstalls, prepareWithRequiredOwners } from "./manual-suppression.ts";
import { publishLazyPrepared } from "./🧩️lazy-install/🟦️.ts";

for (const row of cases) test(row.name, () => {
  const policy = new ManualPluginSuppression();
  if (row.retired) policy.retired("plugin");
  expect(policy.allows("plugin", row.explicit)).toBe(row.allowed);
  if (row.commit) policy.committed("plugin", row.explicit);
  expect(policy.contains("plugin")).toBe(row.remaining);
});

test("refusal and cancellation dispose staged candidates without clearing intent", async () => {
  const policy = new ManualPluginSuppression(); policy.retired("plugin");
  let published = 0, disposed = 0;
  const prepared = () => ({ handle: { id: "bridge" }, publish: () => { published++; return { id: "owner" }; }, dispose: async () => { disposed++; } });
  const pending = new SuppressedPluginInstalls<{ id: string }>(() => {});
  const controller = new AbortController();
  const first = await pending.stage("plugin", Promise.resolve(prepared()), controller.signal, value => value, () => policy.committed("plugin", true));
  expect(pending.settle("plugin", first, false)).toBe(false); await Promise.resolve();
  expect(policy.contains("plugin")).toBe(true); expect(disposed).toBe(1); expect(published).toBe(0);
  const second = new AbortController();
  const secondBridge = await pending.stage("plugin", Promise.resolve(prepared()), second.signal, value => value, () => policy.committed("plugin", true));
  second.abort(); expect(pending.settle("plugin", secondBridge, true)).toBe(false); await Promise.resolve();
  expect(policy.contains("plugin")).toBe(true); expect(disposed).toBe(2); expect(published).toBe(0);
  const third = await pending.stage("plugin", Promise.resolve(prepared()), new AbortController().signal, value => value, () => policy.committed("plugin", true));
  expect(pending.settle("plugin", first, false)).toBe(false); expect(pending.has("plugin")).toBe(true);
  expect(pending.settle("plugin", third, true)).toBe(true); expect(policy.contains("plugin")).toBe(false); expect(published).toBe(1);
});

test("automatic publication rechecks suppression and disposes its prepared owner", async () => {
  const policy = new ManualPluginSuppression(); let disposed = 0, published = 0;
  const prepared = { publish: () => { published++; return "owner"; }, dispose: async () => { disposed++; } };
  policy.retired("plugin");
  await expect(publishLazyPrepared(Promise.resolve(prepared), new AbortController().signal, value => value, () => { if (!policy.allows("plugin", false)) throw Error("suppressed"); })).rejects.toThrow("suppressed");
  expect(published).toBe(0); expect(disposed).toBe(1); expect(policy.contains("plugin")).toBe(true);
});

test("required owners finish before candidate staging and failure disposes it", async () => {
  const events: string[] = [];
  const prepared = () => ({ handle: { dependencies: ["base", "codec"] }, publish: () => ({ dependencies: [] }), dispose: async () => { events.push("disposed"); } });
  const controller = new AbortController();
  const ready = await prepareWithRequiredOwners(Promise.resolve(prepared()), controller.signal, owner => owner.dependencies, async id => { events.push(id); });
  expect(ready.handle.dependencies).toEqual(["base", "codec"]); expect(events).toEqual(["base", "codec"]);
  await expect(prepareWithRequiredOwners(Promise.resolve(prepared()), controller.signal, owner => owner.dependencies, async id => { events.push(id); if (id === "base") throw Error("missing"); })).rejects.toThrow("missing");
  expect(events.slice(-2)).toEqual(["base", "disposed"]);
});
