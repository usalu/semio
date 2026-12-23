import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔢️typed-readout.json";

const scalar = new Ajv({ allErrors: true }).compile({
  type: "object",
  required: ["$schema", "value"],
  additionalProperties: false,
  properties: { $schema: { enum: ["number", "text", "boolean"] }, value: {} },
  oneOf: ["number", "string", "boolean"].map((type, index) => ({ properties: { $schema: { const: ["number", "text", "boolean"][index] }, value: { type } } })),
});

test("every typed scalar reads out as its bare value", () => {
  const rows: [string, string, number][] = [];
  for (const [widget, entry] of Object.entries(fixture.eval) as [string, Record<string, any>][])
    for (const [side, output] of [["in", false], ["out", true]] as const) {
      if (!(side in entry)) continue;
      const channels = "$schema" in entry[side] ? { value: entry[side] } : entry[side];
      for (const [channel, value] of Object.entries(channels)) {
        expect(scalar(value)).toBe(true);
        rows.push([output ? `${widget}@${channel}` : `${widget}@!i${channel}`, `${output ? "→" : "←"} ${JSON.stringify((value as { value: unknown }).value)}`, output ? 1 : 0]);
      }
    }
  const sorted = (list: string[][]) => [...list].sort((left, right) => left[0].localeCompare(right[0]));
  expect(sorted(rows.map(([id, summary]) => [id, summary]))).toEqual(sorted(fixture.rows));
});
