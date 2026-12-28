/** 🔬️ The expectations of the composite fixtures are what three.js and @gltf-transform answer.
 * @see ./🦀️.rs */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { hierarchy, model, shape, type Fixture } from "../🔮️oracle/🟦️.ts";

const fixture: Fixture = JSON.parse(readFileSync(join(import.meta.dir, "../../🧫️fixtures/🔣️.json"), "utf8"));

describe("glTF composite oracles", () => {
  for (const row of fixture.hierarchy) test(row.name, () => expect(row.expected).toEqual(hierarchy(fixture, row)));
  for (const row of fixture.models) test(row.name, async () => expect(row.expected).toEqual(await model(fixture, row)));
  for (const row of fixture.shapes) test(`${row.shape} ${JSON.stringify(row)}`.slice(0, 80), () => expect(row.expected).toEqual(shape(row)));
});
