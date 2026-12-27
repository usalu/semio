import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🏠️native-ownership.json" with { type: "json" };
import { validateNativeOwnership } from "../../🏠️native-ownership/🟦️.ts";

test("hosted codecs retain their definition and require the owning provider's exact receipt", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  expect(validateNativeOwnership(fixture)).toEqual({ local: ["text"], hosted: ["video"] });
  for (const owner of ["stdio", "stdio-video"]) {
    const missing = structuredClone(fixture);
    missing.providers.find(provider => provider.owner === owner)!.receipts = [];
    expect(() => validateNativeOwnership(missing)).toThrow();
  }
  const changed = structuredClone(fixture);
  changed.providers[1]!.receipts[0]!.hash = "c".repeat(64);
  expect(() => validateNativeOwnership(changed)).toThrow();
  const wrongProtocol = structuredClone(fixture);
  wrongProtocol.providers[1]!.receipts[0]!.protocol = "e".repeat(64);
  expect(() => validateNativeOwnership(wrongProtocol)).toThrow();
});
