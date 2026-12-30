import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./capture-photo-contract.schema.json";
import fixture from "./capture-photo-contract.json";
import receiptCases from "./store-publication-receipt.json";

test("capture frames require full revisions, exact operation and bounded PNG descriptor", () => {
  const valid = new Ajv2020().compile(schema);
  expect(valid(fixture.proposal)).toBe(true);
  expect(valid(fixture.receipt)).toBe(true);
  for (const bad of [
    {...fixture.receipt, documentRevision: "98".repeat(8)},
    {...fixture.receipt, operationId: ""},
    {...fixture.receipt, photo: {...fixture.receipt.photo, byteLength: 0}},
    {...fixture.receipt, photo: {...fixture.receipt.photo, width: 0}},
    {...fixture.receipt, photo: {...fixture.receipt.photo, sha256: "AB".repeat(32)}},
    {...fixture.receipt, unexpected: true},
    {...fixture.proposal, stamp: {...fixture.proposal.stamp, interactionRevision: "ef".repeat(8)}},
  ]) expect(valid(bad)).toBe(false);
});

test("the neutral receipt cases distinguish the sole exact funded authority", () => {
  const valid = new Ajv2020().compile({type:"object",additionalProperties:false,required:["cases"],properties:{cases:{type:"array",minItems:6,maxItems:6,items:{type:"object",additionalProperties:false,required:["case","accepted"],properties:{case:{enum:["same","wrong-operation","stale-base","stale-generation","foreign-authority","unfunded"]},accepted:{type:"boolean"}}}}}});
  expect(valid(receiptCases)).toBe(true);
  expect(new Set(receiptCases.cases.map(row => row.case)).size).toBe(6);
  for (const row of receiptCases.cases) expect(row.accepted).toBe(row.case === "same");
});
