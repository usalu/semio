import { expect, test } from "bun:test";
import { Matrix4, OrthographicCamera, Triangle, Vector3 } from "three";
import { sectionFrame, type SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import { bakeModel } from "../../🧊️model/🟦️.ts";
import { Slices } from "../../⏱️slices/🟦️.ts";
import type { SectionView } from "../📐️conic/🟦️.ts";
import { boreSection, type BoxBore } from "./bore-section.ts";
import fixture from "./bore-section-cases.json";

const point = (values: number[]): SectionPoint => [values[0]!, values[1]!, values[2]!];
const bore: BoxBore = {
  min: point(fixture.bore.min), max: point(fixture.bore.max), center: point(fixture.bore.center),
  radius: fixture.bore.radius, axis: 2,
};

for (const row of fixture.planes) test(row.name, async () => {
  const section = { origin: point(row.origin), normal: point(row.normal), hatch: "solid" as const };
  const frame = sectionFrame(section);
  const camera = new OrthographicCamera(-3, 3, 3, -3, 0.1, 100);
  camera.position.copy(new Vector3(...section.normal).normalize().multiplyScalar(15));
  camera.up.set(...frame.v);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const slices = new Slices();
  const model = await bakeModel([], slices);
  const view: SectionView = {
    section, camera, primitives: [], width: 900, height: 900, slices,
    model: { ...model, section: { tolerance: 1e-8, frame, crossed: new Uint8Array(), bodies: [], united: new Map() } },
  };
  const seed = { body: 0, face: 0, loops: [], lines: [], open: [], triangles: [] };
  const open = row.opening === "lower" ? "lower" : "upper";
  const shape: BoxBore = row.blind ? { ...bore, termination: { open, level: open === "lower" ? -0.25 : 0.25 } } : bore;
  const cap = await boreSection(view, projection, seed, shape, new Matrix4());
  expect(cap?.loops).toHaveLength(row.loops);
  const area = cap!.triangles.reduce((sum, [a, b, c]) => sum + new Triangle(new Vector3(...a), new Vector3(...b), new Vector3(...c)).getArea(), 0);
  expect(Math.abs(area - row.area), `measured ${area}, expected ${row.area}`).toBeLessThan(0.01);
});
