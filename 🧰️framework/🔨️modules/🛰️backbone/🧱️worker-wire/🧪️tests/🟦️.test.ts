import Ajv2020 from "ajv/dist/2020";
import { expect, test } from "bun:test";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerRequest } from "../🟦️.ts";
import schema from "../../📨️worker-messages/📬️archive-receipt.schema.json" with { type: "json" };
import vectors from "./🧫️archive-application.json" with { type: "json" };

const oracle = new Ajv2020().compile(schema);

for (const vector of vectors.cases) {
  test(vector.name, () => {
    const value = { ...vectors.base, ...vector.fields };
    for (const field of vector.omit) Reflect.deleteProperty(value, field);
    expect(oracle(value)).toBe(vector.valid);
    const wire = encodeBackboneWorkerRequest(value as Parameters<typeof encodeBackboneWorkerRequest>[0]);
    if (vector.valid) expect(decodeBackboneWorkerRequest(wire)).toEqual(value);
    else expect(() => decodeBackboneWorkerRequest(wire)).toThrow("invalid archive application receipt");
  });
}

for (const vector of vectors.identityCases) {
  test(vector.name, () => {
    const identifier = vector.value.repeat(vector.repeat ?? 1);
    const value = { ...vectors.base, [vector.field]: identifier };
    if (vector.repeat !== undefined) expect(Buffer.byteLength(identifier)).toBeGreaterThan(256);
    const wire = encodeBackboneWorkerRequest(value as Parameters<typeof encodeBackboneWorkerRequest>[0]);
    expect(() => decodeBackboneWorkerRequest(wire)).toThrow("invalid archive application receipt");
  });
}
