import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };

test("the neutral Unicode property fixtures match both ECMAScript and Ajv", () => {
  const ajv = new Ajv();
  for (const row of fixture.patterns) {
    const matcher = new RegExp(row.pattern, "u");
    const validate = ajv.compile({ type: "string", pattern: row.pattern });
    for (const [values, expected] of [[row.valid, true], [row.invalid, false]] as const) {
      for (const value of values) {
        expect(matcher.test(value), row.pattern).toBe(expected);
        expect(validate(value), row.pattern).toBe(expected);
      }
    }
  }
});
