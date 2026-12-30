/** 🧪️ Focused group selection keeps authored members and closes dependencies. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./scope.json" with { type: "json" };
import { mountedCatalogGroupsV1, mountedGroupRecipesV1 } from "../groups.ts";
import { mountedAuthoredOwnerIdsV1, resolveMountedSelectionV1 } from "../../📋️index/selection.ts";

const valid = new Ajv().compile({ type: "object", required: ["tag", "members", "dependency"], additionalProperties: false, properties: { tag: { type: "string" }, members: { type: "array", uniqueItems: true, minItems: 1, items: { type: "string" } }, dependency: { type: "string" } } });
test("focused Norm roster and dependency closure", () => {
  expect(valid(fixture)).toBe(true);
  expect(mountedGroupRecipesV1([fixture.tag]).map(row => row.tag)).toEqual([fixture.tag]);
  expect(mountedAuthoredOwnerIdsV1([fixture.tag])).toEqual(fixture.members);
  const selected = resolveMountedSelectionV1(fixture.members, id => id === "norm-energy" ? [fixture.dependency] : []);
  expect(selected).toContain(fixture.dependency);
  expect(selected.indexOf(fixture.dependency)).toBeLessThan(selected.indexOf("norm-energy"));
  const modules = fixture.members.map(pluginId => ({ pluginId, tags: [fixture.tag] }));
  expect(mountedCatalogGroupsV1({ modules } as never, [fixture.tag])).toEqual([{ tag: fixture.tag, members: fixture.members }]);
  expect(() => mountedGroupRecipesV1(["unknown"])).toThrow();
  expect(() => mountedGroupRecipesV1([fixture.tag, fixture.tag])).toThrow();
});

test("default group roster still covers every authored recipe", () => {
  const recipes = mountedGroupRecipesV1();
  const modules = recipes.map(row => ({ pluginId: row.anchor, tags: [row.tag] }));
  expect(mountedCatalogGroupsV1({ modules } as never).map(row => row.tag)).toEqual(recipes.map(row => row.tag));
  expect(() => mountedCatalogGroupsV1({ modules: [] } as never, [fixture.tag])).toThrow();
});

test("managed Play selects prototype independently from a release publication", async () => {
  const { managedPlayEnvironmentV1 } = await import("../serve.ts");
  const outer = { SEMIO_BUILD_MODE: "release", OTHER: "preserved" };
  expect(managedPlayEnvironmentV1(outer, "http://127.0.0.1:1234")).toEqual({ SEMIO_BUILD_MODE: "prototype", OTHER: "preserved", S_HUB_URL: "http://127.0.0.1:1234", S_LOCAL_ONLY: "0" });
  expect(outer.SEMIO_BUILD_MODE).toBe("release");
});
