import { expect, test } from "bun:test";
import { pluginIdsForTag, validPluginTags } from "./🟦️.ts";
import fixture from "../🧪️tests/🏷️plugin-tags/🔣️.json" with { type: "json" };

test("exact tags select distinct plugin ids in stable order", () => {
  for (const row of fixture.cases) expect(pluginIdsForTag(fixture.manifests, row.tag)).toEqual(row.expected);
});

test("the tag carrier accepts only arrays of strings", () => {
  expect(validPluginTags(["", "tag", "tag"])).toBe(true);
  expect(validPluginTags(["tag", 1])).toBe(false);
  expect(validPluginTags(null)).toBe(false);
});
