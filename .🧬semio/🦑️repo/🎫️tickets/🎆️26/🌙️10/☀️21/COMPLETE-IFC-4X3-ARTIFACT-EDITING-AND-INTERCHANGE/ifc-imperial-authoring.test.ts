/** 📏 Verifies authoring into a project whose length unit is a conversion-based foot. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Decimal from "decimal.js";
import plan from "./ifc-multistorey-units-cases.json";
import vector from "./ifc-imperial-authoring.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { ifcNumber, parseIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const { runIfcIoSteps } = await import(root + "/🚪️io/control.ts");
const { IfcEditHistory } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");
const { insertIfc4x3WallSteps } = await import(root + "/🧬️schema/🏗️authoring/wall.ts");
const { extractIfc4x3Triangles } = await import(root + "/🚪️io/geometry.ts");

test("a conversion-based foot storey retains its physical position and authored dimensions", async () => {
  const carrier = await readFile(new URL("./ifc-multistorey-elevated.ifc", import.meta.url), "utf8");
  const source = carrier.replace("IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)", "IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)")
    .replace("IFCUNITASSIGNMENT((#5))", "IFCUNITASSIGNMENT((#33))")
    .replaceAll("5000.", vector.storeyRawElevationFeet + ".")
    .replace("ENDSEC;\nEND-ISO", "#33=IFCCONVERSIONBASEDUNIT(#34,.LENGTHUNIT.,'FOOT',#35);\n#34=IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0);\n#35=IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(" + vector.footMetres + "),#5);\nENDSEC;\nEND-ISO");
  const original = await parseIfc4x3Step(source);
  const history = await IfcEditHistory.create(original);
  const { name, length, thickness, height, x, y } = plan.inputMetres;
  const diff = await runIfcIoSteps(insertIfc4x3WallSteps(original, {
    kind: "column", name, length, thickness, height, position: { x, y }, storeyId: BigInt(vector.destinationStorey),
    guid: "0BBBBBBBBBBBBBBBBBBBBB", containmentGuid: "0CCCCCCCCCCCCCCCCCCCCC",
  }), {}, "author-foot-column");
  await history.executeAsync({ mutation: "applyDiff", diff }, 0);
  const after = await history.readSnapshot();
  const added = diff.entities.added.map(({ entity }) => entity);
  const nativeFeet = (value: number) => new Decimal(value).div(vector.footMetres).toNumber();
  const profile = added.find(entity => entity.name === "IFCRECTANGLEPROFILEDEF");
  expect(ifcNumber(profile.args[3])).toBeCloseTo(nativeFeet(length), 12);
  expect(ifcNumber(profile.args[4])).toBeCloseTo(nativeFeet(thickness), 12);
  const solid = added.find(entity => entity.name === "IFCEXTRUDEDAREASOLID");
  expect(ifcNumber(solid.args[3])).toBeCloseTo(nativeFeet(height), 12);
  const column = added.find(entity => entity.name === "IFCCOLUMN");
  const geometry = await extractIfc4x3Triangles(after);
  expect(geometry.diagnostics).toEqual([]);
  const mesh = geometry.artifact.find(candidate => candidate.productId === column.id);
  for (const axis of [0, 1, 2]) {
    const positions = mesh.positions.map(point => point[axis]);
    expect(Math.min(...positions)).toBeCloseTo(vector.expectedWorldBoundsMetres[0][axis], 10);
    expect(Math.max(...positions)).toBeCloseTo(vector.expectedWorldBoundsMetres[1][axis], 10);
  }
  await history.undoAsync(1);
  expect(await history.readSnapshot()).toEqual(original);
});
