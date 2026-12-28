import { test, expect } from "vitest";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import { parseCloseWireV1 } from "../🟦️.ts";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../../../🧱️worker-wire/🟦️.ts";

test("close wire vectors agree with schema and round trip", () => {
  const validate = new Ajv2020().compile(schema);
  for (const value of fixture.valid) {
    expect(validate(value)).toBe(true);
    const parsed = parseCloseWireV1(value);
    expect(parsed).toEqual(value);
    if (parsed.kind !== "closeReceipt") expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(parsed))).toEqual(parsed);
    else expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(parsed))).toEqual(parsed);
  }
  for (const value of fixture.invalid) { expect(validate(value)).toBe(false); expect(() => parseCloseWireV1(value)).toThrow(); }
});
