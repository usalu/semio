/** ✋️ Neutral gesture-modifier cases, shared with `🦀️.rs`; the fixtures and draw's declaration conform to the schema, checked with Ajv. */
import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { gestureModifierRowsV1, type GestureModifierV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import draw from "../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️gesture-modifiers/🔣️.json";

test("declared modifiers become the overview rows of the neutral cases", () => {
  const rows = gestureModifierRowsV1(fixture.modifiers as readonly GestureModifierV1[]);
  expect(rows.map((row) => ({ controlId: row.controlId, en: row.label.en, de: row.label.de, keys: row.keys, contexts: row.contexts }))).toEqual(fixture.rows);
});

test("the cases and draw's declaration conform to the schema with unique ids", () => {
  const conforms = new Ajv({ strict: false }).compile(schema);
  for (const list of [fixture.modifiers, draw]) {
    expect(conforms(list) ? [] : conforms.errors).toEqual([]);
    expect(new Set(list.map((modifier) => modifier.id)).size).toBe(list.length);
  }
});
