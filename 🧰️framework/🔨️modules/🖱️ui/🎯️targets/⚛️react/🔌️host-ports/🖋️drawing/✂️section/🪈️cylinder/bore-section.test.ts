import { expect, test } from "bun:test";
import { Group, Matrix4, Mesh, OrthographicCamera, Triangle, Vector3 } from "three";
import { sectionFrame, type SectionPoint } from "../../../✂️section-cut/🟦️.ts";
import { bakeModel } from "../../🧊️model/🟦️.ts";
import { ICON_SOURCE_ROOT } from "../../🗂️layers/🟦️.ts";
import { Slices } from "../../⏱️slices/🟦️.ts";
import type { SectionView } from "../📐️conic/🟦️.ts";
import { analyticSectionBodies } from "../📐️analytic/🟦️.ts";
import type { View } from "../../🔭️view/🟦️.ts";
import { boreSection, registerBoxBore, type BoxBore } from "./bore-section.ts";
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

test("dispatches only a certified bore owned by the complete source", async () => {
  const row = fixture.planes[0]!;
  const section = { origin: point(row.origin), normal: point(row.normal), hatch: "solid" as const };
  const camera = new OrthographicCamera(-3, 3, 3, -3, 0.1, 100);
  camera.position.copy(new Vector3(...section.normal).normalize().multiplyScalar(15));
  camera.lookAt(0, 0, 0); camera.updateMatrixWorld(true);
  const slices = new Slices(), source = new Group(), mesh = new Mesh(); source.add(mesh);
  source.userData[ICON_SOURCE_ROOT] = true;
  const model = await bakeModel([], slices);
  const body = { body: 0, face: 0, slot: 0, material: 0, loops: [], lines: [], open: [], triangles: [] };
  const whole = { ...model, bodies: [{ faces: Int32Array.of(0) }], slots: Int32Array.of(0), materials: Int32Array.of(0) };
  const view = { model: { ...whole, section: { tolerance: 1e-8, frame: sectionFrame(section), crossed: new Uint8Array(), bodies: [body], united: new Map() } },
    section, camera, primitives: [{ object: mesh, instance: 0, layer: "" }], width: 900, height: 900, slices,
    breps: [{ source, payload: { version: 1, edges: [] }, boxBore: bore, matrixWorld: () => new Matrix4().elements }] } as unknown as View;
  expect((await analyticSectionBodies(view, whole)).size).toBe(0);
  const registered = registerBoxBore({ ...bore });
  const certified = { ...view, breps: [{ ...view.breps![0]!, boxBore: registered }] };
  const cap = (await analyticSectionBodies(certified, whole)).get(0);
  expect(cap?.loops).toHaveLength(row.loops);
  const area = cap!.triangles.reduce((sum, [a, b, c]) => sum + new Triangle(new Vector3(...a), new Vector3(...b), new Vector3(...c)).getArea(), 0);
  expect(Math.abs(area - row.area)).toBeLessThan(0.01);
});
