import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️.json" with { type: "json" };
import cases from "./🔣️cases.json" with { type: "json" };
import { parseCloseWireV1 } from "./🟦️.ts";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "../../🧱️worker-wire/🟦️.ts";

test("prepared-close messages follow the neutral schema and the native wire variants", () => {
  const validate = new Ajv().compile(schema);
  for (const row of cases) {
    expect(validate(row.message), row.name).toBe(row.valid);
    if (!row.valid) { expect(() => parseCloseWireV1(row.message)).toThrow(); continue; }
    const parsed = parseCloseWireV1(row.message);
    expect(parsed, row.name).toEqual(row.message);
    const roundTrip = parsed.kind !== "closeReceipt" ? decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(parsed)) : decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(parsed));
    expect(roundTrip, row.name).toEqual(row.message);
  }
});
