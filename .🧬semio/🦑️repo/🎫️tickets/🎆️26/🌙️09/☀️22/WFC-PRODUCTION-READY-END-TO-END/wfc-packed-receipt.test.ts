import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./wfc-packed-receipt-cases.json" with { type: "json" };
import schema from "./wfc-packed-receipt-cases.schema.json" with { type: "json" };
import { packedReceiptDigestV1 } from "./wfc-packed-receipt.ts";

test("receipt pins reject changed or malformed values", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const read = () => packedReceiptDigestV1(Buffer.from(row.receipt), row.pin);
    if (row.success) expect(read(), row.id).toBe(row.pin);
    else expect(read, row.id).toThrow();
  }
});
