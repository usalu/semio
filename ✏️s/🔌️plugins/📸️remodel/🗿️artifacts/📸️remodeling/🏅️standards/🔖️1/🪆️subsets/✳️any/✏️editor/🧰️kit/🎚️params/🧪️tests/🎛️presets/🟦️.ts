/** 🧪️ ajv (third-party) validates the preset table against its schema, as the Rust laws read it. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../🎛️presets/🧬️schema/🔣️.json";
import table from "../../🎛️presets/🔣️.json";

test("the preset table is admissible", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(table), JSON.stringify(validate.errors)).toBe(true);
  expect(table.presets.map((preset) => preset.id)).toEqual(["fast", "balanced", "detailed"]);
});
