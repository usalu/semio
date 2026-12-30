/** 🧬️ The artifact schema and its reader judge the same facets as the snapshot schema they reference. */
import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import document from "../../🧪️tests/🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply/🔣️.after.json";
import artifact from "../🔣️.json";
import snapshot from "../📸️snapshot/🔣️.json";
import { parseIso16757Artifact } from "../🟦️.ts";

const ajv = semioSchemaAjvV1({ strict: false });
ajv.addSchema(snapshot);
const valid = ajv.compile(artifact);
const reads = (value: unknown) => { try { parseIso16757Artifact(value as never, "$"); return true; } catch { return false; } };

test("the artifact admits the committed catalogue document", () => {
  expect(valid(document), JSON.stringify(valid.errors)).toBe(true);
  expect(reads(document)).toBe(true);
  expect(artifact.required).toEqual(snapshot.required);
});

test("every artifact facet refuses an untyped value", () => {
  for (const facet of artifact.required) {
    const broken = { ...document, [facet]: facet === "partNumberInputs" ? { size: "DN20" } : {} };
    expect(valid(broken), facet).toBe(false);
    expect(reads(broken), facet).toBe(false);
  }
});
