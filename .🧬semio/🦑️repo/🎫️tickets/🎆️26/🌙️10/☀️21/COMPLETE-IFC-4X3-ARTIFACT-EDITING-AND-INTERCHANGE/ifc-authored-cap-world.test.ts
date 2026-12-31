/** 🧪 Verifies the source-owned world frame of the authored top face. */
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import { Matrix4, Triangle, Vector3 } from "three";
import { readIfcAuthoredCapWorld } from "./ifc-authored-cap-world.ts";
import plan from "./IFC-AUTHORED-CAP-WORLD-CASE.json";
import schema from "./IFC-AUTHORED-CAP-WORLD-CASE.schema.json";

const source = await Bun.file(plan.fixture).text();
const replace = (text: string, from: string, to: string) => {
  expect(text.split(from)).toHaveLength(2);
  return text.replace(from, () => to);
};
const insert = (text: string, rows: string) => replace(text, "\r\nENDSEC;\r\n\r\nEND-ISO-10303-21;", "\r\n" + rows + "\r\nENDSEC;\r\n\r\nEND-ISO-10303-21;");
const read = (text: string, signal = new AbortController().signal) =>
  readIfcAuthoredCapWorld(text, BigInt(plan.product), BigInt(plan.face), { signal, current() {} });
const area = (positions: readonly (readonly number[])[], triangles: readonly (readonly number[])[]) =>
  triangles.reduce((sum, triangle) => sum + new Triangle(...triangle.map(index => new Vector3(...positions[index]!)) as [Vector3,Vector3,Vector3]).getArea(), 0);

test("authentic direct cap has the actual identity placement, metre units and neutral display", async () => {
  expect(new Ajv({ strict: true }).validate(schema, plan)).toBe(true);
  expect(createHash("sha256").update(source).digest("hex")).toBe(plan.sha256);
  const witness = await read(source);
  expect(witness.item).toBe(BigInt(plan.item));
  expect(witness.face).toBe(BigInt(plan.face));
  expect(witness.faceCount).toBe(plan.faceCount);
  expect(witness.scale).toBe(1);
  expect(witness.transform).toEqual(new Matrix4().toArray());
  expect(witness.style).toBe("diagnostic-neutral");
  expect(witness.positions.every(point => point[2] === 1)).toBe(true);
  expect(area(witness.positions, witness.triangles)).toBeCloseTo(plan.area, 14);
});

test("explicit product rotation, origin and assigned scale move the original authored face", async () => {
  const local = await read(source);
  const { offset, contextOffset, scale } = plan.transformed;
  const placement = "#184= IFCLOCALPLACEMENT($,#11);";
  const real = (values: number[]) => values.map(value => value.toFixed(1)).join(",");
  const product = replace(source, placement, "#184= IFCLOCALPLACEMENT($,#185);");
  const unit = replace(product, "#17= IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);", "#17= IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);");
  const context = replace(unit, "#14= IFCAXIS2PLACEMENT3D(#7,#10,#8);", "#14= IFCAXIS2PLACEMENT3D(#188,#10,#189);");
  const adjusted = insert(context, [
    "#185= IFCAXIS2PLACEMENT3D(#186,#10,#187);",
    "#186= IFCCARTESIANPOINT((" + real(offset) + "));",
    "#187= IFCDIRECTION((0.,1.,0.));",
    "#188= IFCCARTESIANPOINT((" + real(contextOffset) + "));",
    "#189= IFCDIRECTION((0.,-1.,0.));",
  ].join("\r\n"));
  const witness = await read(adjusted);
  const localMatrix = new Matrix4().makeRotationZ(Math.PI / 2).setPosition(...offset as [number,number,number]);
  const matrix = new Matrix4().makeRotationZ(-Math.PI / 2).setPosition(...contextOffset as [number,number,number]).multiply(localMatrix);
  expect(witness.scale).toBe(scale);
  expect(matrix.determinant()).toBeCloseTo(1, 14);
  for (const [index, point] of local.positions.entries()) {
    const expected = new Vector3(...point).applyMatrix4(matrix).multiplyScalar(scale).toArray();
    for (const axis of [0, 1, 2]) expect(witness.positions[index]![axis]!).toBeCloseTo(expected[axis]!, 14);
  }
  expect(witness.triangles).toEqual(local.triangles);
  expect(area(witness.positions, witness.triangles)).toBeCloseTo(plan.area * scale * scale, 14);
});

test("cyclic placement, styled cap, unresolved lower cap and obsolete requests refuse", async () => {
  await expect(read(replace(source, "#184= IFCLOCALPLACEMENT($,#11);", "#184= IFCLOCALPLACEMENT(#184,#11);"))).rejects.toThrow();
  const styled = insert(source, "#990= IFCSTYLEDITEM(#115,(#991),$);\r\n#991= IFCSURFACESTYLE($,.BOTH.,(#992));\r\n#992= IFCSURFACESTYLESHADING(#993,$);\r\n#993= IFCCOLOURRGB($,0.2,0.4,0.6);");
  await expect(read(styled)).rejects.toThrow("ifc.brep.cap-style");
  await expect(readIfcAuthoredCapWorld(source, BigInt(plan.product), 104n, { signal: new AbortController().signal, current() {} })).rejects.toThrow();
  const collapsed = replace(source, "#7= IFCCARTESIANPOINT((0.0,0.0,0.0));", "#7= IFCCARTESIANPOINT((1.E+20,1.E+20,0.0));");
  await expect(read(collapsed)).rejects.toThrow("ifc.brep.cap-placement");
  const cancelled = new AbortController();
  cancelled.abort();
  await expect(read(source, cancelled.signal)).rejects.toThrow();
  const admitted = new AbortController();
  const phases = new Set<string>();
  await expect(readIfcAuthoredCapWorld(source, BigInt(plan.product), BigInt(plan.face), {
    signal: admitted.signal,
    current() {},
    progress({ phase }) {
      phases.add(phase);
      if (phase === "units") admitted.abort();
    },
  })).rejects.toThrow();
  expect(phases.has("placements")).toBe(true);
  expect(phases.has("units")).toBe(true);
  let checked = 0;
  await expect(readIfcAuthoredCapWorld(source, BigInt(plan.product), BigInt(plan.face), {
    signal: new AbortController().signal,
    current() { if (++checked > 2) throw Error("owner replaced"); },
  })).rejects.toThrow("owner replaced");
});
