import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { validObjSourceViewsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/📎️obj-source.ts";
import { modelGlbStepsV1, modelPreparedObjSetStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

test("OBJ source attachment agrees with independent schema and explicit bounds fixture", async () => {
  const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/";
  const schema = await Bun.file(root + "obj-source.schema.json").json();
  const fixture = await Bun.file(root + "obj-source.cases.json").json();
  const validate = new Ajv2020({ allErrors: true, strict: true }).compile(schema);
  for (const row of fixture.cases) {
    expect(validate(row.extension), row.name).toBe(row.schemaValid);
    expect(validObjSourceViewsV1(row.extension, row.views, row.binary), row.name).toBe(row.accepted);
  }
});

test("writer's original OBJ and MTL sources survive GLB validation", () => {
  const primary = new TextEncoder().encode("v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n");
  const mtl = new TextEncoder().encode("newmtl plain\n");
  const steps = modelPreparedObjSetStepsV1({primary, materials: new Map()}, 1_000_000, [
    {path:"scene.obj", role:"obj", sha256:"a".repeat(64), bytes:primary},
    {path:"scene.mtl", role:"mtl", sha256:"b".repeat(64), bytes:mtl},
  ]);
  let built = steps.next(); while (!built.done) built = steps.next();
  const read = modelGlbStepsV1("scene.glb", "", built.value, 1_000_000);
  let result = read.next(); while (!result.done) result = read.next();
  expect(result.value).toEqual(built.value);
});
