import Ajv from "ajv";
import { expect, test } from "bun:test";
import manifestSchema from "../../🧬️schema/🔣️.json";
import { pluginIdsForTag, validPluginTags } from "../../🏷️plugin-tags/🟦️.ts";
import fixture from "./🔣️.json";

const tags = new Ajv().compile(manifestSchema.$defs.PluginTags);
for (const row of fixture.manifests) {
  if ("tags" in row && !tags(row.tags)) throw new Error("Invalid plugin tags fixture");
}

for (const row of fixture.cases) {
  test(`matches the exact tag ${row.tag} and preserves UTF-8 ordering`, () => {
    expect(pluginIdsForTag(fixture.manifests, row.tag)).toEqual(row.ids);
    const independent = [...new Set(fixture.manifests.filter(manifest => manifest.tags?.includes(row.tag)).map(manifest => manifest.pluginId))];
    expect(independent.sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right)))).toEqual(row.ids);
  });
}


test("admits only plugin tag groups accepted by the manifest schema", () => {
  for (const { value, accepted } of fixture.admission) {
    expect(tags(value)).toBe(accepted);
    expect(validPluginTags(value)).toBe(accepted);
  }
  const maxItems = manifestSchema.$defs.PluginTags.maxItems;
  const maxLength = manifestSchema.$defs.PluginTags.items.maxLength;
  for (const value of [
    Array.from({ length: maxItems }, (_, index) => String(index)),
    Array.from({ length: maxItems + 1 }, (_, index) => String(index)),
    ["x".repeat(maxLength)],
    ["x".repeat(maxLength + 1)],
  ]) {
    expect(validPluginTags(value)).toBe(tags(value));
  }
});
