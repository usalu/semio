import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { interactionTargetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/interaction-target.ts";
import cases from "./🧫️interaction-target.json";
import { bindWorldOverlayProgramsV1, leftoverWorldSelectionOverlayV1, leftoverWorldWindowOverlayV1, publishLeftoverWorldSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";
import { spawnedIdOfWindowInstanceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/program-owner.ts";

const primary = { pluginId: "plugin", app: { id: "primary" }, instanceId: 1 };
const child = { pluginId: "plugin", app: { id: "child" }, instanceId: 2 };
const stale = { ...child, instanceId: 3 };
const spawned = [{ id: "child", pluginId: "plugin", appId: "child", instanceId: 2 }, { id: "other", pluginId: "plugin", appId: "child", instanceId: 4 }];
test("interaction output remains with the live originating program and window", () => {
  const sql = new Database(":memory:");
  const identity = sql.query("SELECT $plugin = $candidatePlugin AND $app = $candidateApp AND $instance = $candidateInstance AS same");
  for (const row of cases) {
    const source = row.source === "primary" ? primary : row.source === "child" ? child : stale;
    const matching = spawned.filter(item => (identity.get({ $plugin: source.pluginId, $candidatePlugin: item.pluginId, $app: source.app.id, $candidateApp: item.appId, $instance: source.instanceId, $candidateInstance: item.instanceId }) as { same: number }).same === 1);
    expect(matching.length).toBe(row.source === "child" ? 1 : 0);
    expect(interactionTargetV1(primary as never, spawned, source as never, row.addressed, row.published)).toEqual(row.expected);
  }
  expect(interactionTargetV1(primary as never, [spawned[0]!, { ...spawned[0]!, id: "duplicate" }], child as never)).toBeNull();
  const nested = { id: "child::nested", pluginId: "plugin", appId: "nested", instanceId: 5 };
  expect(interactionTargetV1(primary as never, [...spawned, nested], child as never, "child::nested::world")).toBeNull();
  expect(interactionTargetV1(primary as never, [...spawned, nested], { pluginId: "plugin", app: { id: "nested" }, instanceId: 5 } as never, undefined, "world")).toEqual({ program: "child::nested", windowId: "child::nested::world" });
  sql.close();
});
test("the actual World3d overlay store isolates the resolved spawned document and window", () => {
  const root = {};
  bindWorldOverlayProgramsV1(root, id => spawnedIdOfWindowInstanceV1(id, spawned.map(entry => entry.id)));
  const overlay = { ids: ["selected"], hoveredId: null, gumballActive: false, gumballAnchorId: null };
  const document = interactionTargetV1(primary as never, spawned, child as never)!;
  publishLeftoverWorldSelectionV1(overlay, { kind: "document", program: document.program }, root);
  expect(leftoverWorldSelectionOverlayV1(root, "child")?.ids).toEqual(["selected"]);
  expect(leftoverWorldSelectionOverlayV1(root, null)).toBeNull();
  expect(leftoverWorldSelectionOverlayV1(root, "other")).toBeNull();
  const window = interactionTargetV1(primary as never, spawned, child as never, undefined, "world")!;
  publishLeftoverWorldSelectionV1({ ...overlay, ids: ["window-selection"] }, { kind: "window", windowId: window.windowId! }, root);
  expect(leftoverWorldWindowOverlayV1("child::world", root)?.ids).toEqual(["window-selection"]);
  expect(leftoverWorldWindowOverlayV1("other::world", root)?.ids ?? []).toEqual([]);
});
