import Ajv from "ajv";
import { expect, test } from "bun:test";
import rows from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🧫️worksheet-title.json";

const valid = new Ajv({ unicodeRegExp: true }).compile({
  type: "string",
  minLength: 1,
  maxLength: 31,
  pattern: "^(?!')[^/\\\\?*:\\[\\]\\u0000-\\u001f\\u007f-\\u009f]+(?<!')$",
  not: { pattern: "^([Hh][Ii][Ss][Tt][Oo][Rr][Yy]|\\s+)$" },
});

test("worksheet title corpus matches independent Unicode schema validation", () => {
  for (const row of rows) expect(valid(row.title), JSON.stringify(row.title)).toBe(row.valid);
});
