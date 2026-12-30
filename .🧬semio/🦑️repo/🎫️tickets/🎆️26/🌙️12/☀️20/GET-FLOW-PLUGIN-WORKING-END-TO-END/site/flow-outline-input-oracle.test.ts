import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️flow-command/📄️page-input/🔣️.json" with { type: "json" };
import schema from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️flow-command/📄️page-input/🧬️.json" with { type: "json" };

test("page offset inputs agree with the JSON Schema validator", () => {
  const valid = new Ajv().compile(schema);
  for (const row of fixture.cases) expect(valid(row.offset)).toBe(row.accepted);
  for (const value of ["50", null, {}, -1, 1.5]) expect(valid(value)).toBe(false);
});
