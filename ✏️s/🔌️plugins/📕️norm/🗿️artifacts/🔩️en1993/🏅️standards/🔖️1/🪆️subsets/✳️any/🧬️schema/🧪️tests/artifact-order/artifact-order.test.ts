/** 🧪️ Checks the complete steel artifact against its original snapshot and wire reader. */
import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import rootSchema from "../../🔣️.json" with { type: "json" };
import snapshotSchema from "../../📸️snapshot/🔣️.json" with { type: "json" };
import { parseEn1993Artifact } from "../../🟦️.ts";
import { parseEn1993Snapshot } from "../../📸️snapshot/🟦️.ts";
import fixture from "../../../🎬️scene/🧪️tests/🧫️fixtures/📄️documents/📍️default/🔣️.json" with { type: "json" };

test("root artifact and snapshot use the same field order and preserve the complete document", () => {
  const validate = semioSchemaAjvV1({ strict: false }).compile(rootSchema);
  expect(validate(fixture)).toBe(true);
  expect(parseEn1993Artifact(fixture)).toEqual(fixture);
  expect(parseEn1993Snapshot(fixture)).toEqual(fixture);
  expect(Object.keys(rootSchema.properties)).toEqual(Object.keys(snapshotSchema.properties));
});
