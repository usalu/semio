import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🪜️step-merge.json";

test("native and framework step identities remain distinct", () => {
  for (const { native, framework, expected } of fixture.rows) {
    const start = Math.max(0, ...native);
    const actual = native.concat(framework.map((_, index) => start + index + 1));
    expect(actual).toEqual(expected);
    expect(new Set(actual).size).toBe(actual.length);
  }
});
