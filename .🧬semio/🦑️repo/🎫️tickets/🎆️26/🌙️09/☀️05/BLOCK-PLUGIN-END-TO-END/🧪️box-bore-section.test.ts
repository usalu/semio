import { expect, test } from "bun:test";
import * as THREE from "three";
import fixture from "./🔣️box-bore.json";
import { boxBoreDifference } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🧩️placed/box-bore.ts";
import { cloneGeneratedBoxBore, generatedBoxBoreCap, registerGeneratedBoxBore } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/✂️section/🪈️cylinder/bore-section.ts";
import { analyticSectionBodies } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/✂️section/📐️analytic/🟦️.ts";
import { cutSection, sectionFrame } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️section-cut/🟦️.ts";
import { Slices } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";
import { bakeModel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧊️model/🟦️.ts";

async function sample() {
  const material = new THREE.MeshBasicMaterial(), stockModel = new THREE.Group(), cutterModel = new THREE.Group();
  const stockMesh = new THREE.Mesh(new THREE.BoxGeometry(4,4,4).translate(2,2,2), material), cutterMesh = new THREE.Mesh(new THREE.CylinderGeometry(.5,.5,6,32).translate(2,2,2), material);
  stockModel.add(stockMesh); cutterModel.add(cutterMesh); stockModel.updateMatrixWorld(true); cutterModel.updateMatrixWorld(true);
  const stock = { model: stockModel, exactBox: { size: [4,4,4] as const, frame: stockMesh } }, cutter = { model: cutterModel, cylinder: { frame: cutterMesh, band: { frame: { origin: [2,0,2] as [number, number, number], x: [1,0,0] as [number, number, number], y: [0,0,-1] as [number, number, number], z: [0,1,0] as [number, number, number] }, radius: .5, lower: -1, upper: 5 } } };
  const produced = await boxBoreDifference(stock, cutter, 1, new Slices()); if (!produced?.boxBore) throw new Error("Missing bore");
  produced.model.updateMatrixWorld(true);
  const registered = registerGeneratedBoxBore(produced.boxBore, produced.model); if (!registered) throw new Error("Registration failed");
  const plane = { origin: [0, 2, 0], normal: [0, 1, 0], hatch: "solid" } as const, corners: number[] = [];
  produced.model.traverse((object) => { if (!(object instanceof THREE.Mesh)) return; const position = object.geometry.getAttribute("position"), index = object.geometry.getIndex(), total = index?.count ?? position.count; for (let i=0;i<total;i++) { const at = index?.getX(i) ?? i; corners.push(position.getX(at),position.getY(at),position.getZ(at)); } });
  const cut = cutSection(plane, corners, Array<number>(corners.length / 9).fill(0));
  const body = { ...cut.bodies[0]!, slot: 0, material: 0 }, slices = new Slices(), base = await bakeModel([], slices), camera = new THREE.OrthographicCamera(-5,5,5,-5,.1,100);
  camera.position.set(2,12,2); camera.up.set(0,0,-1); camera.lookAt(2,2,2); camera.updateMatrixWorld();
  const view = { section: plane, camera, primitives: [], width: 400, height: 400, slices, model: { ...base, section: { ...cut, frame: sectionFrame(plane), bodies: [body], united: new Map() } } };
  const projection = new THREE.Matrix4().multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
  const brep = { source: produced.model, matrixWorld: () => produced.model.matrixWorld.toArray(), boxBore: registered };
  return { produced, registered, body, view, projection, brep };
}

test("refines a corroborated perpendicular box bore into a circle and rectangle", async () => {
  const { produced, registered, body, view, projection, brep } = await sample();
  expect(body.loops).toHaveLength(2);
  expect(Object.isFrozen(registered)).toBe(true);
  const cap = await generatedBoxBoreCap(view, projection, body, brep);
  expect(cap?.loops).toHaveLength(2); expect(cap!.triangles.length).toBeGreaterThan(0);
  const area = cap!.triangles.reduce((sum, triangle) => sum + Math.abs(THREE.ShapeUtils.area(triangle.map(([x, , z]) => new THREE.Vector2(x,z)))), 0);
  expect(Math.abs(area - (16 - Math.PI * fixture.radius ** 2))).toBeLessThan(.02);
  produced.dispose?.();
});

test("forged, mutated, oblique, open and misplaced sections keep mesh results", async () => {
  const { produced, registered, body, view, projection, brep } = await sample();
  expect(await generatedBoxBoreCap(view, projection, body, { ...brep, boxBore: { ...registered } })).toBeUndefined();
  expect(await generatedBoxBoreCap(view, projection, { ...body, open: [[[0,0,0],[1,1,1]]] }, brep)).toBeUndefined();
  const oblique = { ...view, section: { ...view.section, normal: [0.1, 1, 0] as const } };
  expect(await generatedBoxBoreCap(oblique, projection, body, brep)).toBeUndefined();
  const misplaced = { ...brep, matrixWorld: () => new THREE.Matrix4().makeTranslation(3,0,0).toArray() };
  expect(await generatedBoxBoreCap(view, projection, body, misplaced)).toBeUndefined();
  const object = produced.model.children[0] as THREE.Mesh; object.geometry.getAttribute("position").setX(0, 5);
  expect(await generatedBoxBoreCap(view, projection, body, brep)).toBeUndefined();
  produced.dispose?.();
});

test("only a source-bound shared-geometry clone can rebind provenance", async () => {
  const { produced, registered, body, view, projection, brep } = await sample(), clone = produced.model.clone(true);
  clone.updateMatrixWorld(true);
  const rebound = cloneGeneratedBoxBore(registered, produced.model, clone);
  expect(rebound).toBeDefined();
  const cloned = { source: clone, matrixWorld: () => clone.matrixWorld.toArray(), boxBore: rebound };
  expect(await generatedBoxBoreCap(view, projection, body, cloned)).toBeDefined();
  expect(cloneGeneratedBoxBore(registered, clone, clone)).toBeUndefined();
  (clone.children[0] as THREE.Mesh).geometry = (clone.children[0] as THREE.Mesh).geometry.clone();
  expect(cloneGeneratedBoxBore(registered, produced.model, clone)).toBeUndefined();
  produced.dispose?.();
});


test("refuses child-transform and unannounced raw buffer mutations", async () => {
  const moved = await sample();
  moved.produced.model.children[0]!.position.x = 1;
  expect(await generatedBoxBoreCap(moved.view, moved.projection, moved.body, moved.brep)).toBeUndefined();
  const altered = await sample();
  const geometry = (altered.produced.model.children[0] as THREE.Mesh).geometry, position = geometry.getAttribute("position");
  (position.array as Float32Array)[0]! += 0.25;
  expect(await generatedBoxBoreCap(altered.view, altered.projection, altered.body, altered.brep)).toBeUndefined();
  moved.produced.dispose?.(); altered.produced.dispose?.();
});


test("rejects incomplete or forged section contours and oversized registrations", async () => {
  const { produced, body, view, projection, brep } = await sample();
  const rectangle = body.loops.findIndex(loop => loop.some(([x]) => x === 0));
  expect(rectangle).toBeGreaterThanOrEqual(0);
  const diamond = [[0,2,2],[2,2,0],[4,2,2],[2,2,4]] as [number, number, number][];
  const forged = { ...body, loops: body.loops.map((loop, index) => index === rectangle ? diamond : loop) };
  expect(await generatedBoxBoreCap(view, projection, forged, brep)).toBeUndefined();
  const outside = { ...view, section: { ...view.section, origin: [0, 5, 0] as const } };
  expect(await generatedBoxBoreCap(outside, projection, body, brep)).toBeUndefined();
  const giant = new THREE.Group(), material = new THREE.MeshBasicMaterial();
  for (let i=0;i<2;i++) { const geometry = new THREE.BufferGeometry(); geometry.setAttribute("position", new THREE.Float32BufferAttribute(new Float32Array(2052 * 3), 3)); giant.add(new THREE.Mesh(geometry,material)); }
  expect(registerGeneratedBoxBore(brep.boxBore!, giant)).toBeUndefined();
  produced.dispose?.();
});

test("retains provenance under an outer translated parent", async () => {
  const { produced, registered, view, projection } = await sample();
  const clone = produced.model.clone(true), descriptor = cloneGeneratedBoxBore(registered, produced.model, clone);
  expect(descriptor).toBeDefined();
  const parent = new THREE.Group(); parent.position.set(1,1,-1); parent.add(clone); parent.updateMatrixWorld(true);
  const plane = { origin: [0,3,0], normal: [0,1,0], hatch: "solid" } as const, corners: number[] = [];
  clone.traverse((object) => { if (!(object instanceof THREE.Mesh)) return; const position=object.geometry.getAttribute("position"), point=new THREE.Vector3(); for(let i=0;i<position.count;i++){point.fromBufferAttribute(position,i).applyMatrix4(object.matrixWorld);corners.push(...point.toArray());} });
  const cut = cutSection(plane,corners,Array<number>(corners.length/9).fill(0)), body = { ...cut.bodies[0]!, slot:0,material:0 };
  const moved = { ...view, section: plane, model: { ...view.model, section: { ...cut, frame: sectionFrame(plane), bodies:[body], united:new Map() } } };
  const brep = { source: clone, boxBore: descriptor, matrixWorld: () => clone.matrixWorld.toArray() };
  expect(await generatedBoxBoreCap(moved,projection,body,brep)).toBeDefined();
  produced.dispose?.();
});


test("analytic section routing consumes the registered source-bound bore", async () => {
  const { produced, body, view, brep } = await sample();
  const primitives = produced.model.children.map(object => ({ object, instance: 0, layer: "" }));
  const model = { ...view.model, bodies: [{ faces: Int32Array.of(0,1) }], slots: Int32Array.of(0,1) };
  const routed = { ...view, model, primitives, breps: [{ ...brep, payload: { version: 1, edges: [] } }] } as unknown as Parameters<typeof analyticSectionBodies>[0];
  const result = await analyticSectionBodies(routed);
  expect(result.get(body.body)?.loops).toHaveLength(2);
  expect(result.get(body.body)?.triangles.length).toBeGreaterThan(0);
  produced.dispose?.();
});


test("material-only styling preserves geometry custody but changed sidedness does not", async () => {
  const { produced, registered, body, view, projection } = await sample(), clone = produced.model.clone(true);
  const rebound = cloneGeneratedBoxBore(registered, produced.model, clone); if (!rebound) throw new Error("Missing rebind");
  const first = clone.children[0] as THREE.Mesh, material = (first.material as THREE.Material).clone(); first.material = material;
  const brep = { source: clone, boxBore: rebound, matrixWorld: () => clone.matrixWorld.toArray() };
  expect(await generatedBoxBoreCap(view, projection, body, brep)).toBeDefined();
  material.side = THREE.BackSide;
  expect(await generatedBoxBoreCap(view, projection, body, brep)).toBeUndefined();
  material.dispose(); produced.dispose?.();
});
