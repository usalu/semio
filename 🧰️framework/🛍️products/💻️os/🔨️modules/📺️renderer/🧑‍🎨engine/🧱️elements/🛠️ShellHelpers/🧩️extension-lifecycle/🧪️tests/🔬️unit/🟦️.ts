import { expect, it } from "vitest";
import isEqual from "lodash/isEqual";
import { pluginSourceActionsV1 } from "../../🟦️.ts";
import fixture from "./modules.json";

it("keeps the announced module on initial discovery and rebuild", () => {
  const catalog = new Set(["editor"]);
  const snapshot = pluginSourceActionsV1({ kind: "snapshot", plugins: fixture.plugins }, catalog);
  expect(isEqual(snapshot.load, fixture.load)).toBe(true);
  const addon = fixture.load[1]!;
  expect(pluginSourceActionsV1({ kind: "built", ...addon }, catalog).load).toEqual([addon]);
  expect(pluginSourceActionsV1({ kind: "removed", pluginId: addon.pluginId }, catalog)).toEqual({ load: [], remove: [addon.pluginId] });
});
