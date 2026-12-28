/** 🧪️ Checks the live index law against language-neutral cases and Ajv. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import fixture from "./🔣️.json" with { type: "json" };
import { assertLiveStdioCatalogIndexV1 } from "../🟦️.ts";

const row = { type: "object", required: ["name", "selection", "modules", "valid"], properties: { name: { type: "string" }, selection: { type: "array", items: { type: "object", required: ["pluginId", "componentPackageId"] } }, modules: { type: "array", items: { type: "object", required: ["pluginId", "packageId", "dialectArtifactKinds"] } }, valid: { type: "boolean" } } };
const validate = new Ajv({ strict: false }).compile({ type: "array", items: row });
test("neutral cases have the expected shape", () => expect(validate(fixture.cases)).toBe(true));
for (const item of fixture.cases) test(item.name, () => {
  const check = () => assertLiveStdioCatalogIndexV1({ modules: item.modules }, item.selection);
  if (item.valid) expect(check).not.toThrow(); else expect(check).toThrow();
});
