import { expect, test } from "bun:test";
import { BoxGeometry, Matrix4, OrthographicCamera, ShapeUtils, SphereGeometry, Vector2 } from "three";
import { cutSection, sectionFrame } from "../../../../✂️section-cut/🟦️.ts";
import { Slices } from "../../../⏱️slices/🟦️.ts";
import { bakeModel } from "../../../🧊️model/🟦️.ts";
import type { SectionView } from "../../📐️conic/🟦️.ts";
import { generatedSphereCap, registerGeneratedSphereSection, sphericalCavityCap, type SphereCavitySection } from "../cavities.ts";
import fixture from "./🔵️certification.json";

const sphere = ({ center, radius }: { center: number[]; radius: number }) => ({ center: [center[0]!, center[1]!, center[2]!] as const, radius });
const stock = sphere(fixture.stock), cavity = sphere(fixture.cavity), crossing = sphere(fixture.crossing);

async function viewAt(height: number) {
  const plane = { origin: [0, 0, height], normal: [0, 0, 1], hatch: "solid" } as const;
  const camera = new OrthographicCamera(-5, 5, 5, -5, 0.1, 100);
  camera.position.set(0, 0, 15); camera.lookAt(0, 0, 0); camera.updateMatrixWorld();
  const slices = new Slices(), model = await bakeModel([], slices), cut = cutSection(plane, [], []);
  const view: SectionView = { section: plane, camera, primitives: [], width: 300, height: 300, slices,
    model: { ...model, section: { ...cut, frame: sectionFrame(plane), bodies: [], united: new Map() } } };
  return { view, projection: new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse) };
}

function triangles(geometries: (SphereGeometry | BoxGeometry)[]) {
  const corners: number[] = [];
  for (const geometry of geometries) {
    const positions = geometry.getAttribute("position"), indices = geometry.getIndex()!;
    for (let i = 0; i < indices.count; i++) {
      const index = indices.getX(i);
      corners.push(positions.getX(index), positions.getY(index), positions.getZ(index));
    }
    geometry.dispose();
  }
  return corners;
}

test("only registered immutable, enclosed and disjoint spheres certify a complete generated cap", async () => {
  const { view: base, projection } = await viewAt(fixture.plane);
  const corners = triangles([new SphereGeometry(stock.radius, 80, 48), new SphereGeometry(cavity.radius, 80, 48).translate(...cavity.center)]);
  const cut = cutSection(base.section!, corners, Array<number>(corners.length / 9).fill(0));
  const body = { ...cut.bodies[0]!, slot: 0, material: 0 };
  const view: SectionView = { ...base, model: { ...base.model, section: { ...cut, frame: sectionFrame(base.section!), bodies: [body], united: new Map() } } };
  const input = { shells: [sphere(fixture.stock), sphere(fixture.cavity)], maxAngle: fixture.maxAngle };
  expect(await generatedSphereCap(view, projection, body, input)).toBeUndefined();
  const registered = registerGeneratedSphereSection(input);
  expect(await generatedSphereCap(view, projection, body, { ...registered })).toBeUndefined();
  const cap = await generatedSphereCap(view, projection, body, registered);
  expect(cap?.loops).toHaveLength(2);
  expect(await generatedSphereCap(view, projection, { ...body }, registered)).toBeUndefined();
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(([x, y]) => new Vector2(x, y)))), 0);
  expect(Math.abs(area - fixture.expectedArea)).toBeLessThan(fixture.areaTolerance);
  const independent = new SphereGeometry(stock.radius, 48, 24);
  independent.computeBoundingSphere();
  expect(independent.boundingSphere!.radius).toBeCloseTo(stock.radius, 5);
  independent.dispose();
  expect(Object.isFrozen(registered)).toBe(true);
  expect(Object.isFrozen(registered.shells)).toBe(true);
  expect(Object.isFrozen(registered.shells[0]!.center)).toBe(true);
  (input.shells[0].center as unknown as number[])[0] = 50;
  expect(registered.shells[0]!.center[0]).toBe(0);
});

test("partial, crossing, overlapping, forged and tangent sections keep the mesh result", async () => {
  const { view, projection } = await viewAt(fixture.plane);
  const corners = triangles([new SphereGeometry(stock.radius, 80, 48)]);
  const cut = cutSection(view.section!, corners, Array<number>(corners.length / 9).fill(0));
  const body = { ...cut.bodies[0]!, slot: 0, material: 0 };
  expect(body.loops).toHaveLength(1);
  const cases: SphereCavitySection[] = [
    { shells: [stock], crossings: [crossing], maxAngle: fixture.maxAngle },
    { shells: [stock], union: [cavity, sphere(fixture.overlappingCavity)], maxAngle: fixture.maxAngle },
    { shells: [stock], crossingUnion: [crossing, cavity], maxAngle: fixture.maxAngle },
    { shells: [stock, cavity, sphere(fixture.overlappingCavity)], maxAngle: fixture.maxAngle },
    { shells: [stock, sphere(fixture.outside)], maxAngle: fixture.maxAngle },
  ];
  for (const candidate of cases) {
    const registered = registerGeneratedSphereSection(candidate);
    expect(await generatedSphereCap(view, projection, body, registered)).toBeUndefined();
    expect(await sphericalCavityCap(view, projection, body, registered)).toBeUndefined();
  }
  const bad = triangles([new BoxGeometry(8, 8, 8)]);
  const box = cutSection(view.section!, bad, Array<number>(bad.length / 9).fill(0));
  const forged = { ...box.bodies[0]!, slot: 0, material: 0 };
  expect(await generatedSphereCap(view, projection, forged, registerGeneratedSphereSection({ shells: [stock], maxAngle: fixture.maxAngle }))).toBeUndefined();
  const tangent = await viewAt(stock.radius);
  expect(await generatedSphereCap(tangent.view, tangent.projection, body, registerGeneratedSphereSection({ shells: [stock, cavity], maxAngle: fixture.maxAngle }))).toBeUndefined();
});

test("registered transverse crossing preserves the independently computed circle difference", async () => {
  const { view, projection } = await viewAt(fixture.plane);
  const seed = { body: 0, face: 0, loops: [], lines: [], open: [], triangles: [] };
  const cap = await generatedSphereCap(view, projection, seed, registerGeneratedSphereSection({ shells: [stock], crossings: [crossing], maxAngle: fixture.maxAngle }));
  expect(cap).toBeDefined();
  const distance = Math.hypot(...stock.center.map((value, axis) => value - crossing.center[axis]!));
  const r = stock.radius, t = crossing.radius;
  const overlap = r * r * Math.acos((distance * distance + r * r - t * t) / (2 * distance * r))
    + t * t * Math.acos((distance * distance + t * t - r * r) / (2 * distance * t))
    - 0.5 * Math.sqrt((-distance + r + t) * (distance + r - t) * (distance - r + t) * (distance + r + t));
  const expected = Math.PI * r * r - overlap;
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(([x, y]) => new Vector2(x, y)))), 0);
  expect(Math.abs(area - expected)).toBeLessThan(fixture.areaTolerance);
});
