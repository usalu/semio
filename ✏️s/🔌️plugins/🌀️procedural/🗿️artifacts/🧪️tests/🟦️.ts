import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import fixture from "./🔣️.json" with { type: "json" };
import { generation2dSnapshotFixtureAssetSelfTests } from "../🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🧪️tests/🔬️snapshot-fixture-asset/🟦️.ts";
import { testGeneration2dPreviewEvalRunContract } from "../🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🟦️.ts";

test("generation 2 naming and media input agree with the shared fixtures", () => {
  generation2dSnapshotFixtureAssetSelfTests();
});
test("generation 2 preview scheduling matches the shared fixture", testGeneration2dPreviewEvalRunContract);

test("generation codec fixture is independently valid", () => {
  const valid = new Ajv().validate({ type: "object", required: ["cases", "encoding"], additionalProperties: false, properties: { encoding: { const: "pack-value" }, cases: { type: "array", minItems: 2, maxItems: 2, items: { type: "object", required: ["dimension", "mutation", "directory"], additionalProperties: false, properties: { dimension: { enum: [2, 3] }, mutation: { type: "string", pattern: "^Generation[23]dMutation$" }, directory: { type: "string", minLength: 1 } } } } } }, fixture);
  expect(valid).toBe(true);
});

for (const row of fixture.cases) {
  test(`generation ${row.dimension} installs its full Pack Value replacement receiver`, () => {
    const source = readFileSync(join(import.meta.dir, "..", row.directory, "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/🦀️.rs"), "utf8");
    const body = source.split(`impl OpBinary for ${row.mutation} {`)[1]?.split("\n}")[0] ?? "";
    const observed = { encoding: body.includes("encode_pack_value(&semio_framework_value::ToValue::to_value(self))") ? "pack-value" : "other", receiver: source.includes(`dsl::artifact_persisted_pack_value_operation!(${row.mutation});`) ? "pack-value" : "other" };
    expect(new Ajv().validate({ type: "object", required: ["encoding", "receiver"], additionalProperties: false, properties: { encoding: { const: fixture.encoding }, receiver: { const: fixture.encoding } } }, observed)).toBe(true);
    expect(body).toContain("encode_pack_value(&semio_framework_value::ToValue::to_value(self))");
    expect(source).toContain(`dsl::original_pack_value_operation_receiving!(${row.mutation});`);
    expect(source).toContain(`dsl::artifact_persisted_pack_value_operation!(${row.mutation});`);
    expect(source).not.toContain(`dsl::artifact_persisted_binary_operation!(${row.mutation});`);
  });
}
