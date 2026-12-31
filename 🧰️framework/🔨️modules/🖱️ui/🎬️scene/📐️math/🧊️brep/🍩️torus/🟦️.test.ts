import { expect, test } from "bun:test";
import { Matrix4, TorusGeometry, Vector3 } from "three";
import Ajv2020 from "ajv/dist/2020";
import fixture from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-torus.json";
import { readTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import cases from "./cases.json";
import schema from "./cases.schema.json";
import { recognizeTorus } from "./🟦️.ts";

test("recognizes only the certified complete native torus", () => {
  expect(new Ajv2020().validate(schema, cases)).toBe(true);
  for (const row of cases.cases) {
    const value = structuredClone(fixture);
    if (row.mutation === "partial") value.edges[0]!.range[1] = Math.PI;
    if (row.mutation === "trim") value.curves2[0]!.direction[0] = 0.5;
    if (row.mutation === "winding") value.loops[0]!.coedges[2]!.forward = true;
    if (row.mutation === "circle") value.curves3[0]!.radius = 0.7;
    if (row.mutation === "flipped") value.faces[0]!.flipped = true;
    if (row.mutation === "ambiguous") value.shells[0]!.faces.push(0);
    if (row.mutation === "vertex") value.vertices[0]!.position[0] += 0.1;
    expect(!!recognizeTorus(value as any)).toBe(row.accepted);
  }
  const shape = recognizeTorus(readTopology(fixture))!;
  expect(shape.major).toBe(2);
  expect(shape.minor).toBe(0.5);
  const rotation = new Matrix4().makeRotationY(0.7).premultiply(new Matrix4().makeTranslation(3, -2, 4));
  const transformed = structuredClone(fixture);
  const transformFrame = (frame: any) => {
    frame.origin = new Vector3().fromArray(frame.origin).applyMatrix4(rotation).toArray();
    for (const key of ["x", "y", "z"]) frame[key] = new Vector3().fromArray(frame[key]).transformDirection(rotation).toArray();
  };
  transformed.vertices[0]!.position = new Vector3(...transformed.vertices[0]!.position as [number, number, number]).applyMatrix4(rotation).toArray();
  for (const curve of transformed.curves3) transformFrame(curve.frame);
  transformFrame(transformed.surfaces[0]!.frame);
  const placed = recognizeTorus(readTopology(transformed))!;
  expect(placed).toBeDefined();
  const geometry = new TorusGeometry(shape.major, shape.minor, 24, 48);
  geometry.applyMatrix4(rotation);
  const positions = geometry.getAttribute("position");
  const origin = new Vector3(...placed.frame.origin), axis = new Vector3(...placed.frame.z);
  for (let i = 0; i < positions.count; i++) {
    const offset = new Vector3().fromBufferAttribute(positions, i).sub(origin);
    const height = offset.dot(axis), radial = offset.addScaledVector(axis, -height).length();
    expect(Math.abs(Math.hypot(radial - placed.major, height) - placed.minor)).toBeLessThan(1e-6);
  }
});
