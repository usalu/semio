import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { expect, test } from "vitest";

const root = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering";
const schema = JSON.parse(readFileSync(root + "/🧬️single-draft/🔣️.json", "utf8"));
const fixture = JSON.parse(readFileSync(root + "/🧪️tests/🧫️fixtures/🔣️single-draft.json", "utf8"));
const validate = new Ajv().compile(schema);
const current = "1." + "a".repeat(64), stale = "0." + "a".repeat(64);

test.each(fixture.cases)("complete single draft: $name", (row) => {
  const input = JSON.parse(JSON.stringify(row.input).replace("$current", current).replace("$stale", stale));
  const shaped = validate(input);
  expect(shaped).toBe(row.shape);
  const result = shaped && row.kind !== "multi" && input.choiceRef === current ? "otter" : shaped && row.kind !== "multi" && typeof input.other === "string" && row.allowOther !== false ? { other: input.other } : undefined;
  expect(result !== undefined).toBe(row.accept);
  if (row.accept) expect(result).toEqual(row.expect);
});
