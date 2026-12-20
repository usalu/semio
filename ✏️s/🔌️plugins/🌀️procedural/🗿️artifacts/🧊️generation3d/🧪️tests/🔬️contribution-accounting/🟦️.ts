import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";

test("both surfaces preserve contribution invalidation receipts", async () => {
  const validate = new Ajv().compile({ type: "object", required: ["surfaces"], properties: { surfaces: { type: "array", uniqueItems: true, minItems: 2, items: { type: "string" } } } });
  expect(validate(fixture)).toBe(true);
  for (const surface of fixture.surfaces) {
    const base = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/";
    const source = await Bun.file(new URL(base + surface + "/🦀️.rs", import.meta.url)).text();
    expect(source).toContain("with_original_mut::<");
    expect(source).toContain("cx.consume_work(performed)");
    expect(source).toContain("cx.consume_retained(progress)");
    expect(source).toContain("invalidated != Some(true)");
    expect(source.indexOf("self.consumed = true", source.indexOf("with_original_mut::<"))).toBeGreaterThan(source.indexOf("invalidated != Some(true)"));
  }
});
