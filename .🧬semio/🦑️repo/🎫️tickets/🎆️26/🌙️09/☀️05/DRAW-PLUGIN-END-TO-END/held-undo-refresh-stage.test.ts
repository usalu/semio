import { expect, test } from "bun:test";
import { settlePluginTurn } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts";

const effect = { tag: "notify", val: { message: "retained" } };
const accept = async () => ({ acknowledgements: [], turns: [] });
const turn = (status: string) => ({ status, effects: [effect], uiPatches: [], nextWake: null, deferredEvents: 0 });

test("snapshot waiting returns retained surfaces and ordinary effects without fabricating idle", async () => {
  const reports: any[] = [];
  const result = await (settlePluginTurn as any)("refresh-snapshot-wait", turn("more-work"), "UserVisible", new Set(), accept, true, undefined, undefined, new Set(["retained"]), (row: unknown) => reports.push(row), undefined, undefined, () => true);
  expect(reports[0].stop).toBe("snapshot-wait");
  expect(result.status).toBe("more-work");
  expect(result.effects).toEqual([effect]);
});

test("snapshot waiting never satisfies a missing first surface", async () => {
  await expect((settlePluginTurn as any)("refresh-missing", turn("idle"), "UserVisible", new Set(["missing"]), accept, true, undefined, undefined, new Set(["missing"]), undefined, undefined, undefined, () => true)).rejects.toThrow("missing");
});

test("cancellable refresh does not take the passive handoff", async () => {
  const reports: any[] = [];
  const cancellation = { signal: new AbortController().signal, events: [] };
  await (settlePluginTurn as any)("refresh-cancellable", turn("idle"), "UserVisible", new Set(), accept, true, undefined, undefined, new Set(), (row: unknown) => reports.push(row), cancellation, undefined, () => true);
  expect(reports[0].stop).toBe("idle");
});
