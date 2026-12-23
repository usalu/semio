/** 🔡️ The TypeScript half of the input constraint law over `🧫️input-constraints`: the text length bound, judged also by Ajv's
 * `maxLength` (which counts Unicode scalar values) as the independent oracle. The Rust half is the builder's unit law. */
import { createRequire } from "node:module";
import { describe, expect, it } from "bun:test";
import fixture from "../🧫️fixtures/🧫️input-constraints/🔣️.json" with { type: "json" };
import { UI_INPUT_FILE_MAX_BYTES, uiTextWithinMaxLength } from "../../🧩️component/🟦️.ts";

const Ajv = createRequire(import.meta.url)("ajv").default;

describe("input constraints", () => {
  it("clips every row to the fixture's expectation, which Ajv accepts and nothing longer passes", () => {
    for (const row of fixture.maxLength) {
      const clipped = uiTextWithinMaxLength(row.text, row.maxLength);
      expect(clipped).toBe(row.expected);
      if (row.maxLength === null) continue;
      const within = new Ajv().compile({ type: "string", maxLength: row.maxLength });
      expect(within(clipped)).toBe(true);
      expect(within(row.text)).toBe(clipped === row.text);
    }
  });

  it("shares the file bound", () => {
    expect(UI_INPUT_FILE_MAX_BYTES).toBe(fixture.fileAnswer.maximumBytes);
  });
});
