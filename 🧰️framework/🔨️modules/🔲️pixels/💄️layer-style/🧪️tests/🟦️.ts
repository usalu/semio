/** 🧪️ Inspector edits of a layer style, with Ajv as the third-party witness that every produced style satisfies the schema. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import { editLayerStyle, type LayerStyle } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const validate = new Ajv({ strict: false }).compile(schema);

test.each(fixture.edits)("$name", row => {
  const result = editLayerStyle(row.current as LayerStyle | null, row.field, row.value);
  if ("fault" in row) return void expect(result).toEqual({ fault: row.fault! });
  expect(result).toEqual({ style: row.style as LayerStyle | null });
  if (row.style) expect(validate(row.style)).toBe(true);
});
