import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };
import { BLOB_CUSTODY_PAGE_BYTES } from "../🟦️.ts";

test("bounded blob custody neutral fixtures satisfy the independent JSON Schema oracle", () => {
  const validate = new Ajv2020({ strict: true }).compile(schema);
  for (const row of cases) expect(validate(row.value), row.name).toBe(row.valid);
  const lease = "a".repeat(64);
  expect(validate({ kind: "write", lease, offset: 0, limit: BLOB_CUSTODY_PAGE_BYTES })).toBe(true);
  expect(validate({ kind: "write", lease, offset: 0, limit: BLOB_CUSTODY_PAGE_BYTES + 1 })).toBe(false);
  expect(validate({ kind: "page", offset: 0, end: false, bytes: Array(BLOB_CUSTODY_PAGE_BYTES + 1).fill(0) })).toBe(false);
});
