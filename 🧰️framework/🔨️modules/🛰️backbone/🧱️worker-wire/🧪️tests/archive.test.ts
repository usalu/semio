import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import schema from "../../📨️worker-messages/📬️archive-receipt.schema.json" with { type: "json" };
import cases from "./archive.json" with { type: "json" };
import { decodeBackboneWorkerRequest, encodeBackboneWorkerRequest } from "../🟦️.ts";

const valid = new Ajv().compile(schema);

for (const group of ["accepted", "rejected"] as const) {
  for (const row of cases[group]) test(`archive receipt ${group} ${JSON.stringify(row)}`, () => {
    const message = { ...cases.owner, ...row };
    expect(valid(message)).toBe(group === "accepted");
    const roundTrip = () => decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(message as Parameters<typeof encodeBackboneWorkerRequest>[0]));
    if (group === "accepted") expect<unknown>(roundTrip()).toEqual(message);
    else expect(roundTrip).toThrow();
  });
}
