/** 🧪️ Ajv confirms against the command schemas which typed tolerance and radius texts are whole numbers in range. */
import Ajv from "ajv";
import { expect, test } from "bun:test";

import radius from "../../🎮️commands/🪄️set-selection-radius/🧬️schema/🔣️.json";
import tolerance from "../../🎮️commands/🌊️set-fill-tolerance/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const ajv = new Ajv({ strict: false });
const validators = { setFillTolerance: ajv.compile(tolerance), setSelectionRadius: ajv.compile(radius) };

test("every accepted text is the recorded whole number and every refused one is none", () => {
  for (const { action, value, expected } of fixture.cases) {
    expect(Number(value)).toBe(expected);
    expect(validators[action as keyof typeof validators]({ value: Number(value) })).toBe(true);
  }
  for (const { action, value } of fixture.refused) expect(validators[action as keyof typeof validators]({ value: Number(value) }), value).toBe(false);
});
