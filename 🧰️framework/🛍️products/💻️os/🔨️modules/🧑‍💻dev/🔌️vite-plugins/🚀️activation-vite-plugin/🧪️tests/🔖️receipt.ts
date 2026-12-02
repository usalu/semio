import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./🔖️receipt.json";
import { activationReceiptDeltaV1 } from "../🔖️receipt/🟦️.ts";

test("only exact owned publications suppress reload and built events", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["before", "after", "owned", "reload", "built"], properties: { before: {type:"array"}, after:{type:"array"}, owned:{type:"array"}, reload:{type:"boolean"}, built:{type:"array"} } } });
  expect(valid(cases)).toBe(true);
  for (const row of cases) expect(activationReceiptDeltaV1(row.before, row.after, new Map(row.owned as [string,string][]))).toEqual({ reload: row.reload, built: row.built });
});
