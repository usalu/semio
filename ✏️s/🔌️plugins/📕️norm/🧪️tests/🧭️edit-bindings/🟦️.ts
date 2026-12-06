/** 🧭️ Closed binding lookup vectors stay language-neutral and schema checked. */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { expect, runLaws, test } from "../🧰️law-harness/🟦️.ts";
import { produce } from "immer";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import schema from "../🧫️fixtures/🧭️edit-bindings/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../🧫️fixtures/🧭️edit-bindings/🧫️cases/🔣️.json" with { type: "json" };
import curveEdit from "../../🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📈️indexed-curve-edit/🔣️.json" with { type: "json" };
test("binding capability vectors have closed expected shapes", () => {
  const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  expect(validate({ ...fixture, extra: true })).toBe(false);
  expect(new Set(fixture.cases.map(row => row.path)).size).toBe(fixture.cases.length);
});

test("VDI indexed curve edit preserves the other points", () => {
  const { id, newPoints } = curveEdit.mutation.ChangeCurvePoints;
  expect(curveEdit.path).toBe(`curves[id=${id}].points[${curveEdit.index}].y`);
  const points = produce(curveEdit.before, draft => {
    draft[curveEdit.index]!.y = curveEdit.value;
  });
  expect(points).toEqual(newPoints);
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "structural-actions-retain-their-own-bindings": { subject: () => runLaws(["binding capability"]) },
    "typed-setters-retain-concrete-selectors": { subject: () => runLaws(["VDI indexed"]) },
  },
});
