import { expect, test } from "bun:test";
import * as THREE from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import fixture from "./🔣️box-bore.json";
import { prepareCutModels, type PlacedCutModel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🧩️placed/🟦️.ts";
import { boxBoreDifference } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🧩️placed/box-bore.ts";
import { Slices } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";

function scene(lower = fixture.lower, upper = fixture.upper) {
  const material = new THREE.MeshBasicMaterial(), stockModel = new THREE.Group(), cutterModel = new THREE.Group();
  const stockGeometry = new THREE.BoxGeometry(...fixture.size as [number, number, number]).translate(2, 2, 2);
  const stockMesh = new THREE.Mesh(stockGeometry, material); stockModel.add(stockMesh);
  const cutterGeometry = new THREE.CylinderGeometry(fixture.radius, fixture.radius, upper - lower, fixture.radialSegments).translate(2, (upper + lower) / 2, 2);
  const cutterMesh = new THREE.Mesh(cutterGeometry, material); cutterModel.add(cutterMesh);
  stockModel.updateMatrixWorld(true); cutterModel.updateMatrixWorld(true);
  return { stock: { model: stockModel, exactBox: { size: fixture.size as [number, number, number], frame: stockMesh } }, cutter: { model: cutterModel, cylinder: { band: { frame: { origin: [2, 0, 2] as [number, number, number], x: [1, 0, 0] as [number, number, number], y: [0, 0, -1] as [number, number, number], z: [0, 1, 0] as [number, number, number] }, radius: fixture.radius, lower, upper }, frame: cutterMesh } } };
}

test("aligned through bore produces watertight stock with analytic rims", async () => {
  const { stock, cutter } = scene(), result = await boxBoreDifference(stock, cutter, 4, new Slices());
  expect(result).toBeDefined(); if (!result) throw new Error("Missing bore");
  expect(result.cutLinework?.edges.length).toBe(14);
  const meshes: THREE.Mesh[] = []; result.model.traverse(node => { if (node instanceof THREE.Mesh) meshes.push(node); });
  expect(meshes).toHaveLength(2);
  const edges = new Map<string, { count: number; direction: number }>(); let volume = 0;
  for (const mesh of meshes) {
    const position = mesh.geometry.getAttribute("position"), index = mesh.geometry.getIndex();
    const point = (at: number) => new THREE.Vector3().fromBufferAttribute(position, index ? index.getX(at) : at);
    for (let i = 0; i < (index?.count ?? position.count); i += 3) {
      const a=point(i),b=point(i+1),c=point(i+2);volume+=a.dot(b.clone().cross(c))/6;
      for (const [from,to] of [[a,b],[b,c],[c,a]] as const) { const x=from.toArray().join(","),y=to.toArray().join(","),key=x<y?`${x}/${y}`:`${y}/${x}`,edge=edges.get(key)??{count:0,direction:0};edge.count++;edge.direction+=x<y?1:-1;edges.set(key,edge); }
    }
  }
  for (const edge of edges.values()) expect(edge).toEqual({count:2,direction:0});
  expect(volume).toBeGreaterThan(64 - Math.PI * fixture.radius ** 2 * 4 - .1);
  expect(volume).toBeLessThan(64 - Math.PI * fixture.radius ** 2 * 4 + .1);
  result.dispose?.();
});

test("partial and off-axis cutters fall back", async () => {
  const partial = scene(-1, 3); expect(await boxBoreDifference(partial.stock, partial.cutter, 4, new Slices())).toBeUndefined();
  const tilted = scene(); tilted.cutter.cylinder.frame.rotation.x = .1; tilted.cutter.model.updateMatrixWorld(true);
  expect(await boxBoreDifference(tilted.stock, tilted.cutter, 4, new Slices())).toBeUndefined();
});


test("refuses altered operand geometry and source textures", async () => {
  const box = scene(); const stockMesh = box.stock.exactBox.frame;
  stockMesh.geometry.getAttribute("position").setX(0, 3.5);
  expect(await boxBoreDifference(box.stock, box.cutter, 4, new Slices())).toBeUndefined();
  const cylinder = scene(); const toolMesh = cylinder.cutter.cylinder.frame;
  toolMesh.geometry.getAttribute("position").setX(0, 5);
  expect(await boxBoreDifference(cylinder.stock, cylinder.cutter, 4, new Slices())).toBeUndefined();
  const texture = scene(); texture.stock.exactBox.frame.material.map = new THREE.Texture();
  expect(await boxBoreDifference(texture.stock, texture.cutter, 4, new Slices())).toBeUndefined();
});


test("other exactly aligned axes preserve bore ownership", async () => {
  for (const axis of [0, 2] as const) {
    const { stock, cutter } = scene(), mesh = cutter.cylinder.frame;
    mesh.geometry.dispose(); mesh.geometry = new THREE.CylinderGeometry(fixture.radius, fixture.radius, 6, fixture.radialSegments); mesh.matrixAutoUpdate = false;
    if (axis === 0) mesh.matrix.makeBasis(new THREE.Vector3(0, 1, 0), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 0, -1));
    else mesh.matrix.makeBasis(new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 0, 1), new THREE.Vector3(0, -1, 0));
    mesh.matrix.setPosition(2, 2, 2); cutter.model.updateMatrixWorld(true);
    const band = { ...cutter.cylinder.band, frame: { ...cutter.cylinder.band.frame, origin: [0, 0, 0] as [number, number, number] }, lower: -3, upper: 3 };
    const result = await boxBoreDifference(stock, { ...cutter, cylinder: { frame: mesh, band } }, 4, new Slices());
    expect(result?.boxBore?.axis).toBe(axis);
    result?.dispose?.();
  }
});


test("placed cutting dispatches the certified through-bore producer", async () => {
  const { stock, cutter } = scene();
  const result = await prepareCutModels<PlacedCutModel>([{ ...stock, role: "subject" as const }, { ...cutter, role: "cutter" as const }], new Slices());
  expect(result).toHaveLength(1);
  expect(result[0]!.boxBore?.axis).toBe(fixture.axis as 0 | 1 | 2);
  expect(result[0]!.cutLinework?.edges).toHaveLength(14);
  result[0]!.dispose?.();
});


async function importedCylinder(override?: THREE.BufferGeometry) {
  const original = scene(), geometry = override ?? original.cutter.cylinder.frame.geometry;
  const position = geometry.getAttribute("position"), index = geometry.getIndex();
  const positions = Buffer.from(position.array.buffer, position.array.byteOffset, position.array.byteLength);
  const indices = index ? Buffer.from(index.array.buffer, index.array.byteOffset, index.array.byteLength) : Buffer.alloc(0);
  const offset = (positions.length + 3) & ~3, bin = Buffer.alloc((offset + indices.length + 3) & ~3);
  positions.copy(bin, 0); indices.copy(bin, offset);
  geometry.computeBoundingBox(); const bounds = geometry.boundingBox!;
  const doc = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, ...(index ? { indices: 1 } : {}) }] }], buffers: [{ byteLength: bin.length }], bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: positions.length, target: 34962 }, ...(index ? [{ buffer: 0, byteOffset: offset, byteLength: indices.length, target: 34963 }] : [])], accessors: [{ bufferView: 0, componentType: 5126, count: position.count, type: "VEC3", min: bounds.min.toArray(), max: bounds.max.toArray() }, ...(index ? [{ bufferView: 1, componentType: index.array instanceof Uint16Array ? 5123 : 5125, count: index.count, type: "SCALAR" }] : [])] };
  const json = Buffer.from(JSON.stringify(doc)), jsonLength = (json.length + 3) & ~3, bytes = Buffer.alloc(12 + 8 + jsonLength + 8 + bin.length, 0x20);
  bytes.writeUInt32LE(0x46546c67, 0); bytes.writeUInt32LE(2, 4); bytes.writeUInt32LE(bytes.length, 8);
  bytes.writeUInt32LE(jsonLength, 12); bytes.writeUInt32LE(0x4e4f534a, 16); json.copy(bytes, 20);
  const header = 20 + jsonLength; bytes.writeUInt32LE(bin.length, header); bytes.writeUInt32LE(0x004e4942, header + 4); bin.copy(bytes, header + 8);
  const parsed = await new GLTFLoader().parseAsync(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength), "");
  let mesh: THREE.Mesh | undefined; parsed.scene.traverse(node => { if (node instanceof THREE.Mesh) mesh = node; });
  if (!mesh) throw new Error("Missing imported mesh");
  parsed.scene.updateMatrixWorld(true);
  return { stock: original.stock, cutter: { model: parsed.scene, cylinder: { band: original.cutter.cylinder.band, frame: mesh } }, mesh };
}

test("GLB BufferGeometry cylinder is corroborated and reaches placed bore", async () => {
  const { stock, cutter, mesh } = await importedCylinder();
  expect(mesh.geometry).toBeInstanceOf(THREE.BufferGeometry);
  expect(mesh.geometry).not.toBeInstanceOf(THREE.CylinderGeometry);
  const result = await prepareCutModels<PlacedCutModel>([{ ...stock, role: "subject" as const }, { ...cutter, role: "cutter" as const }], new Slices());
  expect(result).toHaveLength(1);
  expect(result[0]!.boxBore?.axis).toBe(fixture.axis as 0 | 1 | 2);
  expect(result[0]!.cutLinework?.edges).toHaveLength(14);
  result[0]!.dispose?.();
});

test("imported cylinder annotation cannot authorize altered GLB triangles", async () => {
  const { stock, cutter, mesh } = await importedCylinder();
  mesh.geometry.getAttribute("position").setX(0, 5);
  expect(await boxBoreDifference(stock, cutter, 4, new Slices())).toBeUndefined();
});


test("imported cylinder requires intact indexed caps and matching band", async () => {
  const altered = await importedCylinder(), index = altered.mesh.geometry.getIndex()!;
  index.setX(0, index.getX(1));
  expect(await boxBoreDifference(altered.stock, altered.cutter, 4, new Slices())).toBeUndefined();
  const trimmed = await importedCylinder();
  trimmed.mesh.geometry.setDrawRange(0, trimmed.mesh.geometry.getIndex()!.count - 3);
  expect(await boxBoreDifference(trimmed.stock, trimmed.cutter, 4, new Slices())).toBeUndefined();
  const wrongBand = await importedCylinder();
  const band = { ...wrongBand.cutter.cylinder.band, radius: fixture.radius * 1.1 };
  expect(await boxBoreDifference(wrongBand.stock, { ...wrongBand.cutter, cylinder: { ...wrongBand.cutter.cylinder, band } }, 4, new Slices())).toBeUndefined();
});


test("quarter-turn roundoff is accepted but genuine tilt and radial stretch fall back", async () => {
  const rotated = scene(); rotated.cutter.cylinder.frame.rotation.x = Math.PI / 2; rotated.cutter.cylinder.frame.position.y = 4;
  rotated.cutter.model.updateMatrixWorld(true);
  expect((await boxBoreDifference(rotated.stock, rotated.cutter, 4, new Slices()))?.boxBore?.axis).toBe(2);
  const tilted = scene(); tilted.cutter.cylinder.frame.rotation.x = Math.PI / 2 + 1e-8; tilted.cutter.cylinder.frame.position.y = 4;
  tilted.cutter.model.updateMatrixWorld(true);
  expect(await boxBoreDifference(tilted.stock, tilted.cutter, 4, new Slices())).toBeUndefined();
  const stretched = scene(); stretched.cutter.cylinder.frame.rotation.x = Math.PI / 2; stretched.cutter.cylinder.frame.position.y = 4; stretched.cutter.cylinder.frame.scale.x = 1 + 1e-9;
  stretched.cutter.model.updateMatrixWorld(true);
  expect(await boxBoreDifference(stretched.stock, stretched.cutter, 4, new Slices())).toBeUndefined();
  const long = scene(-1e10, 1e10);
  const aligned = await boxBoreDifference(long.stock, long.cutter, 4, new Slices());
  expect(aligned?.boxBore?.axis).toBe(1); aligned?.dispose?.();
  long.cutter.cylinder.frame.rotation.x = Math.PI / 2; long.cutter.cylinder.frame.position.y = 4;
  long.cutter.model.updateMatrixWorld(true);
  expect(await boxBoreDifference(long.stock, long.cutter, 4, new Slices())).toBeUndefined();
});


function weldedAlternateCylinder(polygonCaps = false) {
  if (!fixture.alternate.weld || !fixture.alternate.reverseVertices || !fixture.alternate.reverseTriangles || !fixture.alternate.rotateTriangleVertices || fixture.alternate.sideDiagonal !== "opposite") throw new Error("Invalid alternate mesh case");
  const input = scene().cutter.cylinder.frame.geometry, position = input.getAttribute("position"), source = input.getIndex()!, n = fixture.radialSegments;
  const points: number[][] = [], map = new Map<string, number>(), remap: number[] = [];
  for (let i=0;i<position.count;i++) {
    const point = [position.getX(i), position.getY(i), position.getZ(i)], key = point.join(":"), prior = map.get(key);
    if (prior === undefined) { remap.push(points.length); map.set(key, points.length); points.push(point); } else remap.push(prior);
  }
  const faces: number[][] = [];
  for (let i=0;i<n;i++) {
    const a=remap[i]!, b=remap[n+1+i]!, c=remap[n+1+(i+1)%n]!, d=remap[(i+1)%n]!;
    faces.push([a,b,c],[a,c,d]);
  }
  if (polygonCaps) for (let i=1;i<n-1;i++) {
    faces.push([remap[0]!,remap[i]!,remap[i+1]!], [remap[n+1]!,remap[n+1+i+1]!,remap[n+1+i]!]);
  } else for (let i=6*n;i<source.count;i+=3) faces.push([remap[source.getX(i)]!,remap[source.getX(i+1)]!,remap[source.getX(i+2)]!]);
  const output = new THREE.BufferGeometry(), reversed = [...points].reverse();
  output.setAttribute("position", new THREE.Float32BufferAttribute(reversed.flat(),3));
  output.setIndex(faces.reverse().flatMap(([a,b,c]) => [points.length - 1 - b!,points.length - 1 - c!,points.length - 1 - a!]));
  return output;
}

test("reordered welded GLB with alternate side diagonals reaches placed bore", async () => {
  const input = await importedCylinder(weldedAlternateCylinder());
  const result = await prepareCutModels<PlacedCutModel>([{ ...input.stock, role: "subject" }, { ...input.cutter, role: "cutter" }], new Slices());
  expect(result).toHaveLength(1);
  expect(result[0]!.boxBore?.axis).toBe(fixture.axis as 0 | 1 | 2);
  expect(result[0]!.cutLinework?.edges).toHaveLength(14);
  result[0]!.dispose?.();
});


test("non-indexed reordered GLB is certified by welded surface topology", async () => {
  const input = await importedCylinder(weldedAlternateCylinder().toNonIndexed());
  expect(input.mesh.geometry.getIndex()).toBeNull();
  const result = await boxBoreDifference(input.stock, input.cutter, 4, new Slices());
  expect(result?.boxBore?.axis).toBe(fixture.axis as 0 | 1 | 2);
  result?.dispose?.();
});

test("welded alternatives with reversed, missing or deformed triangles fall back", async () => {
  const inverted = weldedAlternateCylinder(), invertedIndex = inverted.getIndex()!, a = invertedIndex.getX(0), b = invertedIndex.getX(1);
  invertedIndex.setX(0,b); invertedIndex.setX(1,a);
  const reversed = await importedCylinder(inverted);
  expect(await boxBoreDifference(reversed.stock,reversed.cutter,4,new Slices())).toBeUndefined();
  const absent = weldedAlternateCylinder(), original = absent.getIndex()!;
  absent.setIndex(Array.from({ length: original.count - 3 }, (_, i) => original.getX(i)));
  const incomplete = await importedCylinder(absent);
  expect(await boxBoreDifference(incomplete.stock,incomplete.cutter,4,new Slices())).toBeUndefined();
  const stretched = weldedAlternateCylinder(), position = stretched.getAttribute("position");
  position.setX(0, position.getX(0) + .02);
  const deformed = await importedCylinder(stretched);
  expect(await boxBoreDifference(deformed.stock,deformed.cutter,4,new Slices())).toBeUndefined();
});


test("reordered cylinder produces the same result as the canonical GLB", async () => {
  const first = await importedCylinder(), second = await importedCylinder(weldedAlternateCylinder());
  const a = await boxBoreDifference(first.stock, first.cutter, 4, new Slices()), b = await boxBoreDifference(second.stock, second.cutter, 4, new Slices());
  expect(a).toBeDefined(); expect(b).toBeDefined();
  expect(a!.cutLinework).toEqual(b!.cutLinework);
  for (let i=0;i<2;i++) {
    const left=(a!.model.children[i] as THREE.Mesh).geometry.getAttribute("position"), right=(b!.model.children[i] as THREE.Mesh).geometry.getAttribute("position");
    expect([...left.array]).toEqual([...right.array]);
  }
  a!.dispose?.(); b!.dispose?.();
});

test("welded duplicated faces and incorrect axial levels are refused", async () => {
  const duplicate = weldedAlternateCylinder(), index = duplicate.getIndex()!;
  for (let i=0;i<3;i++) index.setX(i,index.getX(i+3));
  const duplicateInput = await importedCylinder(duplicate);
  expect(await boxBoreDifference(duplicateInput.stock,duplicateInput.cutter,4,new Slices())).toBeUndefined();
  const displaced = weldedAlternateCylinder(), position=displaced.getAttribute("position");
  position.setY(0,position.getY(0)+.01);
  const displacedInput = await importedCylinder(displaced);
  expect(await boxBoreDifference(displacedInput.stock,displacedInput.cutter,4,new Slices())).toBeUndefined();
});


test("alternative convex cap triangulations are certified", async () => {
  const input = await importedCylinder(weldedAlternateCylinder(true));
  const result = await boxBoreDifference(input.stock,input.cutter,4,new Slices());
  expect(result?.boxBore?.axis).toBe(fixture.axis as 0 | 1 | 2);
  result?.dispose?.();
});
