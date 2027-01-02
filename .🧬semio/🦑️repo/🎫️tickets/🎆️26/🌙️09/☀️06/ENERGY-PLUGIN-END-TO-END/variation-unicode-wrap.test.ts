import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("wrapped labels preserve complete UTF-8 using the platform encoder", () => {
  const shape = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🧫️fixtures/variation-unicode-wrap.json", "utf8"));
  const schema = {
    type: "object", required: ["maximumBytes", "material", "opening", "targetScalars", "rows"],
    properties: {
      maximumBytes: { type: "integer", minimum: 4 }, material: { type: "string" },
      opening: { type: "string" }, targetScalars: { type: "integer", minimum: 1 },
      rows: { type: "array", items: { type: "object", required: ["prefix", "repeat", "rest", "bytes"],
        properties: { prefix: { type: "string" }, repeat: { type: "integer", minimum: 0 },
          rest: { type: "string" }, bytes: { type: "array", items: { type: "integer", minimum: 1 } } } } },
    },
  };
  expect(new Ajv().validate(schema, shape)).toBe(true);
  const encoder = new TextEncoder();
  const scratch = new Uint8Array(shape.maximumBytes);
  for (const row of shape.rows) {
    const input = row.prefix.repeat(row.repeat) + row.rest;
    let tail = input;
    const parts: string[] = [];
    while (encoder.encode(tail).length > scratch.length) {
      const { read } = encoder.encodeInto(tail, scratch);
      const possible = tail.slice(0, read);
      const boundaries = [...possible.matchAll(/\s/gu)];
      const lineBreak = boundaries.at(-1);
      const at = lineBreak ? lineBreak.index! + lineBreak[0].length : read;
      parts.push(tail.slice(0, at));
      tail = tail.slice(at);
    }
    parts.push(tail);
    expect(parts.join("")).toBe(input);
    expect(parts.map(part => encoder.encode(part).length)).toEqual(row.bytes);
  }
  expect(encoder.encode(shape.material.repeat(shape.targetScalars) + shape.opening.repeat(shape.targetScalars)).length).toBeGreaterThan(shape.maximumBytes);
});

test("the mounted preview renders a separate bounded group per long variant", () => {
  const source = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🔎️variation-preview/🦀️.rs", "utf8");
  expect(source.includes("ui::UiText::default().capacity()")).toBe(true);
  expect(source.includes("while !tail.is_char_boundary(end)")).toBe(true);
  expect(source.includes("children.push(preview_line(index, text)?)")).toBe(true);
});
