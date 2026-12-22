import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { add } from "mathjs";
import schema from "../🔣️.json";
import math from "../../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/🧫️fixtures/⏱️retained-math/🔣️.json";

const number = (value: number) => ({ $schema: "number", value });

test("validates a display envelope with the independent math result", () => {
  const values = math.rows.find(row => row.id === "add")!;
  const input = values.input as { a: ReturnType<typeof number>; b: ReturnType<typeof number> };
  const evaluated = number(add(input.a.value, input.b.value));
  expect(evaluated).toEqual(values.output.sum! as typeof evaluated);

  const envelope = {
    version: 1,
    generation: "7",
    source: {
      tree: {
        neurons: [
          { id: "slider", kind: "input", params: {}, tree: null },
          { id: "$flow", kind: "math.add", params: { b: input.b }, tree: null },
        ],
        synapses: [{ id: "wire", from: "slider", fromPort: "number", to: "$flow", toPort: "a" }],
      },
      seeds: { slider: { number: input.a } },
    },
    channels: { "$flow": { in: input, out: { sum: evaluated } } },
  };
  const validate = new Ajv2020().compile(schema);

  expect(validate(envelope)).toBe(true);
  expect(validate({ ...envelope, channels: null })).toBe(true);
  expect(validate({ ...envelope, generation: "07" })).toBe(false);
  expect(validate({ ...envelope, version: 2 })).toBe(false);
  expect(validate({ ...envelope, source: { ...envelope.source, tree: {} } })).toBe(false);
  expect(validate({ ...envelope, channels: { "$flow": { out: { sum: evaluated } } } })).toBe(false);
  expect(validate({ ...envelope, baseline: true })).toBe(false);
});
