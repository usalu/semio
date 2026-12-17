import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🪪️step-keys.json";

test("step keys remain unique as sources advance", () => {
  for (const { native, framework, expected } of fixture.rows) {
    const actual = [ ...native.map(sequence => `native.${sequence}`), ...framework.map(sequence => `framework.${sequence}`) ];
    expect(actual).toEqual(expected);
    expect(new Set(actual).size).toBe(actual.length);
  }
  expect(fixture.rows[0].expected.filter(key => fixture.rows[1].expected.includes(key))).toEqual(["native.2", "framework.1", "framework.2"]);
});
