import { expect, test } from "bun:test";
import { historyRefreshOwnerV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🧾️history-owner.ts";

test("refreshes only on open and owner changes, and again after close", () => {
  const a = { pluginId: "plugin-a", instanceId: 1 };
  const b = { pluginId: "plugin-b", instanceId: 1 };
  expect(historyRefreshOwnerV1(null, false, a)).toEqual({ owner: null, refresh: false });
  expect(historyRefreshOwnerV1(null, true, a)).toEqual({ owner: a, refresh: true });
  expect(historyRefreshOwnerV1(a, true, { ...a })).toEqual({ owner: a, refresh: false });
  expect(historyRefreshOwnerV1(a, true, b)).toEqual({ owner: b, refresh: true });
  expect(historyRefreshOwnerV1(b, true, { ...b, instanceId: 2 }).refresh).toBe(true);
  expect(historyRefreshOwnerV1(b, false, b)).toEqual({ owner: null, refresh: false });
  expect(historyRefreshOwnerV1(null, true, b).refresh).toBe(true);
  expect(historyRefreshOwnerV1(b, true, null)).toEqual({ owner: null, refresh: false });
});
