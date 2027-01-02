import { expect, test } from "bun:test";
import schema from "./🧬️schema/🔣️.json";
import { MAX_EXACT_PREVIEW_LABELS, MAX_EXACT_SOURCE_BYTES } from "./🟦️.ts";

test("exact worker exports the schema's source and label limits", () => {
  expect(MAX_EXACT_SOURCE_BYTES).toBe(schema.$defs.sourceBytes.maxItems);
  expect(MAX_EXACT_PREVIEW_LABELS).toBe(schema.$defs.result.properties.labels.properties.faces.maxItems);
  expect(MAX_EXACT_PREVIEW_LABELS).toBe(schema.$defs.result.properties.labels.properties.edges.maxItems);
});
