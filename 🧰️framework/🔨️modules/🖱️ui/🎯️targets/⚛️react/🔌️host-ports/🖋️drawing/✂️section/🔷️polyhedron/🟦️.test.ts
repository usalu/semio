import { expect, test } from "bun:test";
import { Group, Line3, Matrix4, Mesh, OrthographicCamera, Plane, Vector3 } from "three";
import tetrahedron from "../../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-tetrahedron.json";
import { readTopology } from "../../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import { recognizeConvexPolyhedron } from "../../../../../../🎬️scene/📐️math/🧊️brep/🔷️polyhedron/🟦️.ts";
import { cutSection, sectionFrame } from "../../../✂️section-cut/🟦️.ts";
import { analyticSectionBodies } from "../📐️analytic/🟦️.ts";
import { polyhedralCap } from "./🟦️.ts";
import cases from "./cases.json";

const solid = recognizeConvexPolyhedron(readTopology(tetrahedron))!;
const slices = { due: () => false, pause: async () => {}, tick: async () => {} };
function setup(plane: { origin: number[]; normal: number[] }, world = new Matrix4()) {
  const points = solid.faces.flatMap(face => {
    const ring = face.ring.map(point => new Vector3(...point).applyMatrix4(world));
    return Array.from({ length: ring.length - 2 }, (_, i) => [ring[0]!, ring[i+1]!, ring[i+2]!]).flatMap(triangle => triangle.flatMap(p => p.toArray()));
  });
  const section = plane as any;
  const result = cutSection(section, points, new Int32Array(points.length / 9));
  const body = result.bodies[0];
  const view = { section, model: { section: { tolerance: result.tolerance, frame: sectionFrame(section) } }, slices } as any;
  const source = { payload: { polyhedron: solid }, matrixWorld: () => world.toArray() } as any;
  return { view, source, body: body && { ...body, slot: 0, material: 0 } };
}

test("shared plane cases agree with Three.js line-plane intersections", async () => {
  for (const row of cases) {
    const { view, source, body } = setup(row);
    const cap = body && await polyhedralCap(view, source, body);
    expect(!!cap).toBe(row.accepted);
    if (!cap) continue;
    expect(cap.loops[0]).toHaveLength(row.count);
    const plane = new Plane().setFromNormalAndCoplanarPoint(new Vector3(...row.normal as [number,number,number]).normalize(), new Vector3(...row.origin as [number,number,number]));
    const oracle: Vector3[] = [];
    for (const edge of tetrahedron.edges) {
      const a = new Vector3(...tetrahedron.vertices[edge.start]!.position as [number,number,number]);
      const b = new Vector3(...tetrahedron.vertices[edge.end]!.position as [number,number,number]);
      const p = plane.intersectLine(new Line3(a,b), new Vector3());
      if (p && !oracle.some(q => q.distanceTo(p) < 1e-8)) oracle.push(p);
    }
    expect(oracle.length).toBe(row.count);
    for (const point of cap.loops[0]!) expect(oracle.some(q => q.distanceTo(new Vector3(...point)) < 1e-8)).toBe(true);
    expect(cap.triangles.length).toBe(row.count);
  }
});

test("affine placement and mesh section corroboration", async () => {
  const matrix = new Matrix4().set(2,0.3,0,5, 0,1.5,0.2,-4, 0.1,0,0.8,2, 0,0,0,1);
  const plane = { origin: [5, -4, 2.8], normal: [0,0,1] };
  const { view, source, body } = setup(plane, matrix);
  expect(body).toBeDefined();
  const cap = await polyhedralCap(view, source, body!);
  expect(cap).toBeDefined();
  const oraclePlane = new Plane(new Vector3(0,0,1), -2.8);
  const oracle: Vector3[] = [];
  for (const edge of tetrahedron.edges) {
    const a = new Vector3(...tetrahedron.vertices[edge.start]!.position as [number,number,number]).applyMatrix4(matrix);
    const b = new Vector3(...tetrahedron.vertices[edge.end]!.position as [number,number,number]).applyMatrix4(matrix);
    const intersection = oraclePlane.intersectLine(new Line3(a,b), new Vector3());
    if (intersection && !oracle.some(p => p.distanceTo(intersection) < 1e-8)) oracle.push(intersection);
  }
  expect(cap!.loops[0]!.length).toBe(oracle.length);
  for (const p of cap!.loops[0]!) expect(oracle.some(q => q.distanceTo(new Vector3(...p)) < 1e-8)).toBe(true);
  const wrong = { ...body!, loops: [body!.loops[0]!.map(p => [p[0] + 0.2, p[1], p[2]] as const)] };
  expect(await polyhedralCap(view, source, wrong)).toBeUndefined();
  expect(await polyhedralCap(view, source, { ...body!, open: [[[0,0,0],[1,1,1]]] })).toBeUndefined();
  const singular = { ...source, matrixWorld: () => new Matrix4().makeScale(1,1,0).toArray() };
  expect(await polyhedralCap(view, singular, body!)).toBeUndefined();
});


test("analytic routing binds the cap to exactly one owning mesh body", async () => {
  const { view, source, body } = setup({ origin: [0,0,1], normal: [0,0,1] });
  const root = new Group(), mesh = new Mesh(), other = new Mesh();
  root.add(mesh);
  source.source = root;
  view.breps = [source]; view.camera = new OrthographicCamera();
  view.primitives = [{ object: mesh }, { object: mesh }];
  view.model.section.bodies = [body];
  view.model.bodies = [{ faces: Int32Array.from([0,1]) }];
  view.model.slots = Int32Array.from([0,1]);
  expect((await analyticSectionBodies(view)).size).toBe(1);
  view.primitives[1] = { object: other };
  expect((await analyticSectionBodies(view)).size).toBe(0);
  view.primitives[1] = { object: mesh };
  view.model.section.bodies.push({ ...body, body: 1 });
  view.model.bodies.push({ faces: Int32Array.from([1]) });
  expect((await analyticSectionBodies(view)).size).toBe(0);
});

test("accepts bounded mesh noise and refuses near-vertex ambiguity", async () => {
  const { view, source, body } = setup({ origin: [0,0,1], normal: [0,0,1] });
  const shift = view.model.section.tolerance * 2;
  const noisy = { ...body!, loops: [body!.loops[0]!.map(p => [p[0] + shift, p[1], p[2]] as const)] };
  expect(await polyhedralCap(view, source, noisy)).toBeDefined();
  const near = setup({ origin: [0,0,2-1e-8], normal: [0,0,1] });
  expect(await polyhedralCap(near.view, near.source, body!)).toBeUndefined();
});
