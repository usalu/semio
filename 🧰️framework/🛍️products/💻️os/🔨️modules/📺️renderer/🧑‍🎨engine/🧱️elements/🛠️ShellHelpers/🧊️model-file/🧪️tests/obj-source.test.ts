import { describe, expect, test } from "vitest";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./🧫️fixtures/obj-source.schema.json";
import fixture from "./🧫️fixtures/obj-source.cases.json";
import { OBJ_SOURCE_EXTENSION, validObjSourceViewsV1 } from "../🔄️conversion/📎️obj-source.ts";
import { modelGlbStepsV1, modelPreparedObjSetStepsV1 } from "../🔄️conversion/🟦️.ts";

const validate = new Ajv2020({ allErrors: true, strict: true }).compile(schema);
describe("embedded OBJ source v1", () => {
  test("uses the vendor extension name", () => expect(OBJ_SOURCE_EXTENSION).toBe("SEMIO_obj_source"));
  for (const row of fixture.cases) test(row.name, () => {
    expect(validate(row.extension)).toBe(row.schemaValid);
    expect(validObjSourceViewsV1(row.extension, row.views, row.binary)).toBe(row.accepted);
  });
});

test("writer output with absent OBJ and MTL media types passes the GLB reader", () => {
  const primary = new TextEncoder().encode("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
  const mtl = new TextEncoder().encode("newmtl plain\n");
  const steps = modelPreparedObjSetStepsV1({ primary, materials: new Map() }, 1_000_000, [
    { path: "scene.obj", role: "obj", sha256: "a".repeat(64), bytes: primary },
    { path: "scene.mtl", role: "mtl", sha256: "b".repeat(64), bytes: mtl },
  ]);
  let built = steps.next();
  while (!built.done) built = steps.next();
  const glb = built.value;
  const length = new DataView(glb.buffer, glb.byteOffset, glb.byteLength).getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + length)));
  const extension = document.extensions[OBJ_SOURCE_EXTENSION];
  expect(validate(extension)).toBe(true);
  expect(extension.files.every((file: Record<string, unknown>) => !("mediaType" in file))).toBe(true);
  const read = modelGlbStepsV1("scene.glb", "", glb, 1_000_000);
  let result = read.next();
  while (!result.done) result = read.next();
  expect(result.value).toEqual(glb);
});
