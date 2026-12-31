import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "../../🧱️elements/🔌️PluginRuntime/💼️job-ledger/🧬️preview.schema.json";
import fixture from "./preview.json";
import { decodeSpawnedJobPreviewV1 } from "../../🧱️elements/🔌️PluginRuntime/💼️job-ledger/🟦️.ts";

test("bounded preview agrees with the independent schema", () => {
 const validate = new Ajv2020().compile(schema);
 for (const row of fixture.cases) { expect(validate(row.input)).toBe(row.valid); expect(decodeSpawnedJobPreviewV1(new TextEncoder().encode(JSON.stringify(row.input))) !== undefined).toBe(row.valid); }
 expect(decodeSpawnedJobPreviewV1(new Uint8Array([255]))).toBeUndefined();
 expect(decodeSpawnedJobPreviewV1(new Uint8Array(513))).toBeUndefined();
});
