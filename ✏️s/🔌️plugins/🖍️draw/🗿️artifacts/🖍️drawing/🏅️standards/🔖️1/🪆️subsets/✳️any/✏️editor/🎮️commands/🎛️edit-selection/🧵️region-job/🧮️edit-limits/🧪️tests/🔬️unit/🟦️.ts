/** 🧪️ The edit limits against cases worked out by hand from the four constants; no library covers them. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import { fits } from "../../🟦️.ts";

describe("edit limits of a shared drawing", () => {
  for (const row of fixture.cases) test(row.name, () => {
    expect(fits(row.runs.flatMap((run) => Array<number>(run.times).fill(run.length)))).toBe(row.fits);
  });
});
