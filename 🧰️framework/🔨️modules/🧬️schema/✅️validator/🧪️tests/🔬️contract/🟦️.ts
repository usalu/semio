import { expect, test } from "bun:test";
import { proveJsonSchemaSubsetContractV1 } from "../🟦️.ts";

/** 🧬️ Runs the owned JSON Schema subset contract against AJV as a bun test. */
test("json schema subset contract matches AJV", async () => {
  expect(await proveJsonSchemaSubsetContractV1()).toBeGreaterThan(0);
}, 60_000);
