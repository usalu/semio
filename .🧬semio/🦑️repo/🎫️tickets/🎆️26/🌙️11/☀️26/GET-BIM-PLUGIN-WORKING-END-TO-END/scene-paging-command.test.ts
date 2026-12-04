import { expect, test } from "bun:test";
import fixture from "./scene-paging-command-fixture.json";
import { withMountedScenePagingV1, withScenePagingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️scene-paging/🟦️.ts";

test("command view preserves exact current requests and marks only mounted World bodies", () => {
  const result = withMountedScenePagingV1(fixture.view, fixture.kinds);
  expect(result.treeWindows.slice(0, 2)).toEqual(fixture.view.treeWindows);
  expect(result.treeWindows.filter(row => row.nodeKey === fixture.support).map(row => row.bodyKey)).toEqual(fixture.expectedBodies);
  expect(withMountedScenePagingV1(result, fixture.kinds)).toEqual(result);
  const noWindows = { windowInstances: [] };
  expect(withMountedScenePagingV1(noWindows, fixture.kinds)).toBe(noWindows);
});

test("capability admission never discards active page requests", () => {
  const requests = Array.from({ length: 128 }, (_, index) => ({ bodyKey: "world-body", nodeKey: `framework.resource.v1.${index}`, offset: index, rows: 1 }));
  expect(() => withScenePagingV1({ treeWindows: requests }, ["world-body"])).toThrow();
  expect(() => withScenePagingV1({ treeWindows: requests }, ["world-body"], true)).toThrow();
  const full = [...requests.slice(0, 127), { bodyKey: "other", nodeKey: "row", offset: 0, rows: 1 }];
  const result = withScenePagingV1({ treeWindows: full }, ["world-body"], true);
  expect(result.treeWindows).toHaveLength(128);
  expect(result.treeWindows.slice(0, 127)).toEqual(requests.slice(0, 127));
  expect(result.treeWindows[127].nodeKey).toBe(fixture.support);
});
