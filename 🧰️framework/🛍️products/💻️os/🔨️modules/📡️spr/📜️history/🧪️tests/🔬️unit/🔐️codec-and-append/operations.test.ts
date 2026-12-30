import { expect, test } from "bun:test";
import Ajv from "ajv";
import corpus from "./operations.json" with { type: "json" };

const admitted = new Ajv().compile({
  type: "object",
  properties: { forward: { type: "integer", maximum: corpus.maximum }, inverse: { type: "integer", maximum: corpus.maximum } },
  required: ["forward", "inverse"],
});

test.each(corpus.cases)("$id", ({ forward, inverse, writeInverse, accepted }) => {
  expect(admitted({ forward, inverse: writeInverse ? inverse : 0 })).toBe(accepted);
});
