import { expect, test } from "bun:test";
import { BoxGeometry, Matrix4, OrthographicCamera, ShapeUtils, SphereGeometry, Vector2 } from "three";
import { exactSpherePlaneDisk } from "../../../../🔪️solid-cut/🌐️sphere-source/contact.ts";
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


test("a certified near-pole cavity restores a hole missed by the Three mesh", async () => {
  const { view: base, projection } = await viewAt(fixture.nearPole.height);
  const corners = triangles([new SphereGeometry(stock.radius, 80, 48), new SphereGeometry(cavity.radius, fixture.nearPole.widthSegments, fixture.nearPole.heightSegments).rotateY(fixture.nearPole.rotation).translate(...cavity.center)]);
  const cut = cutSection(base.section!, corners, Array<number>(corners.length / 9).fill(0));
  const body = { ...cut.bodies[0]!, slot: 0, material: 0 };
  expect(body.loops).toHaveLength(1);
  const view: SectionView = { ...base, model: { ...base.model, section: { ...cut, frame: sectionFrame(base.section!), bodies: [body], united: new Map() } } };
  const input = { shells: [stock, cavity], maxAngle: fixture.maxAngle };
  expect(await generatedSphereCap(view, projection, body, input)).toBeUndefined();
  const registered = registerGeneratedSphereSection(input);
  expect(await generatedSphereCap(view, projection, { ...body }, registered)).toBeUndefined();
  const cap = await generatedSphereCap(view, projection, body, registered);
  expect(cap?.loops).toHaveLength(2);
  expect(cap!.body).toBe(body.body);
  expect(cap!.face).toBe(body.face);
  const signedArea = (loop: NonNullable<typeof cap>["loops"][number]) => ShapeUtils.area(loop.map(([x, y]) => new Vector2(x, y)));
  expect(signedArea(cap!.loops[0]!) * signedArea(cap!.loops[1]!)).toBeLessThan(0);
  const expectedRadius = Math.sqrt(cavity.radius ** 2 - fixture.nearPole.height ** 2);
  for (const [x, y] of cap!.loops[1]!) expect(Math.hypot(x - cavity.center[0], y - cavity.center[1])).toBeCloseTo(expectedRadius, 10);
  expect(Math.abs(Math.abs(signedArea(cap!.loops[1]!)) - Math.PI * expectedRadius ** 2)).toBeLessThan(Math.PI * expectedRadius ** 2 * 0.1);
  const altered = { ...body, loops: body.loops.map(loop => loop.map(([x, y, z]) => [x + 1, y, z] as [number, number, number])) };
  const alteredView = { ...view, model: { ...view.model, section: { ...view.model.section!, bodies: [altered] } } };
  expect(await generatedSphereCap(alteredView, projection, altered, registered)).toBeUndefined();
  const cancelled = new Error("cancelled");
  class CancelledSlices extends Slices {
    due() { return true; }
    async pause(): Promise<void> { throw cancelled; }
  }
  await expect(generatedSphereCap({ ...view, slices: new CancelledSlices() }, projection, body, registered)).rejects.toBe(cancelled);
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(([x, y]) => new Vector2(x, y)))), 0);
  const expected = Math.PI * (stock.radius ** 2 - fixture.nearPole.height ** 2 - expectedRadius ** 2);
  expect(Math.abs(area - expected)).toBeLessThan(fixture.areaTolerance);
});

test("recovers a certified tiny cut through an already perforated section", async () => {
  const { height, widthSegments, heightSegments, rotation, presentCavity } = fixture.nearPole;
  const present = sphere(presentCavity);
  const { view: base, projection } = await viewAt(height);
  const corners = triangles([
    new SphereGeometry(stock.radius, 80, 48),
    new SphereGeometry(cavity.radius, widthSegments, heightSegments).rotateY(rotation).translate(...cavity.center),
    new SphereGeometry(present.radius, 48, 24).translate(...present.center),
  ]);
  const cut = cutSection(base.section!, corners, Array<number>(corners.length / 9).fill(0));
  const body = { ...cut.bodies[0]!, slot: 0, material: 0 };
  expect(body.loops).toHaveLength(2);
  const makeView = (sectionBody: typeof body): SectionView => ({ ...base, model: { ...base.model,
    section: { ...cut, frame: sectionFrame(base.section!), bodies: [sectionBody], united: new Map() } } });
  const registered = registerGeneratedSphereSection({ shells: [stock, cavity, present], maxAngle: fixture.maxAngle });
  const cap = await generatedSphereCap(makeView(body), projection, body, registered);
  expect(cap?.loops).toHaveLength(3);
  const area = (loop: typeof body.loops[number]) => Math.abs(ShapeUtils.area(loop.map(([x, y]) => new Vector2(x, y))));
  const foundHoles = cap!.loops.slice(1).map(area).sort((a, b) => a - b);
  const expectedTiny = Math.PI * (cavity.radius ** 2 - height ** 2);
  expect(foundHoles[0]!).toBeGreaterThan(expectedTiny * 0.9);
  expect(foundHoles[0]!).toBeLessThan(expectedTiny * 1.01);
  expect(foundHoles[1]!).toBeCloseTo(Math.PI * present.radius ** 2, 1);
  const total = cap!.triangles.reduce((sum, triangle) => sum + area([...triangle]), 0);
  expect(Math.abs(total - (Math.PI * (stock.radius ** 2 - height ** 2 - present.radius ** 2) - expectedTiny))).toBeLessThan(fixture.areaTolerance);
  const holeOnly = { ...body, loops: [...body.loops].sort((a, b) => area(a) - area(b)).slice(0, 1) };
  expect(await generatedSphereCap(makeView(holeOnly), projection, holeOnly, registered)).toBeUndefined();
});


test("draws a certified positive axis-aligned pole slice without inventing a tangent cap", async () => {
  const { radius, height, viewHalfWidth, tolerance } = fixture.axisPole;
  const { view: base } = await viewAt(height);
  const camera = new OrthographicCamera(-viewHalfWidth, viewHalfWidth, viewHalfWidth, -viewHalfWidth, 0.1, 100);
  camera.position.set(0, 0, 15); camera.lookAt(0, 0, 0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view = { ...base, camera, model: { ...base.model, section: { ...base.model.section!, tolerance } } };
  const seed = { body: 0, face: 0, loops: [], lines: [], open: [], triangles: [] };
  const registered = registerGeneratedSphereSection({ shells: [{ center: [0, 0, 0], radius }], maxAngle: fixture.maxAngle });
  const cap = await generatedSphereCap(view, projection, seed, registered);
  expect(cap?.loops).toHaveLength(1);
  const expectedSquared = Number((1n << 100n) - ((1n << 50n) - 1n) ** 2n) / 2 ** 100;
  for (const [x, y] of cap!.loops[0]!) expect(Math.abs((x * x + y * y) / expectedSquared - 1)).toBeLessThan(1e-12);
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(([x, y]) => new Vector2(x, y)))), 0);
  expect(area / (Math.PI * expectedSquared)).toBeGreaterThan(0.9);
  const tangent = await viewAt(1);
  expect(await generatedSphereCap(tangent.view, tangent.projection, seed, registered)).toBe(seed);
  const outside = await viewAt(1 + 2 ** -50);
  expect(await generatedSphereCap(outside.view, outside.projection, seed, registered)).toBe(seed);
  const translated = registerGeneratedSphereSection({ shells: [{ center: [0, 0, 1], radius }], maxAngle: fixture.maxAngle });
  const translatedView = await viewAt(2 - 2 ** -50);
  const translatedCap = await generatedSphereCap({ ...translatedView.view, camera, model: { ...translatedView.view.model, section: { ...translatedView.view.model.section!, tolerance: 1e-14 } } }, projection, seed, translated);
  expect(translatedCap?.loops).toHaveLength(1);
  for (const [x, y] of translatedCap!.loops[0]!) expect(Math.abs((x * x + y * y) / expectedSquared - 1)).toBeLessThan(1e-12);
});


test("draws an oblique certified pole slice at its independently calculated center", async () => {
  const { radius, origin, normal, viewHalfWidth, tolerance } = fixture.obliquePole;
  const plane = { origin: [origin[0]!, origin[1]!, origin[2]!] as const, normal: [normal[0]!, normal[1]!, normal[2]!] as const, hatch: "solid" } as const;
  const frame = sectionFrame(plane), cut = cutSection(plane, [], []), slices = new Slices(), model = await bakeModel([], slices);
  const center = [3 - 9 * 2 ** -49 / 25, 4 - 12 * 2 ** -49 / 25, 0];
  const camera = new OrthographicCamera(-viewHalfWidth, viewHalfWidth, viewHalfWidth, -viewHalfWidth, 0.1, 100);
  camera.position.set(center[0]! + 6, center[1]! + 8, 0); camera.up.set(0, 0, 1); camera.lookAt(center[0]!, center[1]!, 0); camera.updateMatrixWorld(); camera.updateProjectionMatrix();
  const projection = new Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const view: SectionView = { section: plane, camera, primitives: [], width: 300, height: 300, slices,
    model: { ...model, section: { ...cut, tolerance, frame, bodies: [], united: new Map() } } };
  const seed = { body: 0, face: 0, loops: [], lines: [], open: [], triangles: [] };
  const registered = registerGeneratedSphereSection({ shells: [{ center: [0, 0, 0], radius }], maxAngle: fixture.maxAngle });
  const cap = await generatedSphereCap(view, projection, seed, registered);
  expect(cap?.loops).toHaveLength(1);
  const delta = 2 ** -49, expectedSquared = 6 * delta - 9 * delta ** 2 / 25;
  const coordinates = ([x, y, z]: readonly number[]) => new Vector2((x! - center[0]!) * frame.u[0] + (y! - center[1]!) * frame.u[1] + z! * frame.u[2], (x! - center[0]!) * frame.v[0] + (y! - center[1]!) * frame.v[1] + z! * frame.v[2]);
  for (const point of cap!.loops[0]!) expect(Math.abs(coordinates(point).lengthSq() / expectedSquared - 1)).toBeLessThan(1e-7);
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(ShapeUtils.area(triangle.map(coordinates))), 0);
  expect(area / (Math.PI * expectedSquared)).toBeGreaterThan(0.9);
});


test("exact dyadic disk computation handles extreme scales and rejects contact", () => {
  for (const radius of [1e-200, 1e200]) {
    const result = exactSpherePlaneDisk({ center: [0, 0, 0], radius }, [0, 0, 0], [3, 4, 0]);
    expect(result).toBeDefined();
    expect(Math.abs(result!.radius / radius - 1)).toBeLessThan(1e-14);
    expect(result!.center).toEqual([0, 0, 0]);
  }
  expect(exactSpherePlaneDisk({ center: [0, 0, 0], radius: 5 }, [3, 4, 0], [3, 4, 0])).toBeUndefined();
  expect(exactSpherePlaneDisk({ center: [0, 0, 0], radius: 5 }, [3, 4.1, 0], [3, 4, 0])).toBeUndefined();
});
