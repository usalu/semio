/** 🧪️ Checks multi-bore host attribution against a language-neutral worker fixture. */
import { expect, test } from "bun:test";
import * as THREE from "three";
import loadManifold from "manifold-3d";
import fixture from "./multi-bore.json";
import { prepareCutModels, type PlacedCutModel } from "../🟦️.ts";
import { Slices } from "../../../🖋️drawing/⏱️slices/🟦️.ts";
import { ICON_CUTTER_SOURCE, ICON_SOURCE_LAYER } from "../../../🖋️drawing/🗂️layers/🟦️.ts";

function sources(): PlacedCutModel[] {
  const size = fixture.size as [number, number, number], stock = new THREE.Group();
  const stockMesh = new THREE.Mesh(new THREE.BoxGeometry(...size).translate(size[0] / 2, size[1] / 2, size[2] / 2), new THREE.MeshStandardMaterial({ opacity: .6, transparent: true }));
  stockMesh.userData[ICON_SOURCE_LAYER] = fixture.layers[1]; stock.add(stockMesh);
  const tools = fixture.centers.map((center, index) => {
    const model = new THREE.Group(); model.position.fromArray(center);
    const mesh = new THREE.Mesh(new THREE.CylinderGeometry(fixture.radius, fixture.radius, fixture.upper - fixture.lower, 64).rotateX(Math.PI / 2), new THREE.MeshStandardMaterial({ opacity: .3 + index * .2, transparent: true }));
    mesh.userData[ICON_SOURCE_LAYER] = fixture.layers[index * 2]; model.add(mesh); model.updateMatrixWorld(true);
    return { model, role: "cutter" as const, hasBrep: true, exactGlb: new Uint8Array([index + 2]), cylinder: { frame: model, band: { frame: { origin: [0, 0, 0] as [number, number, number], x: [1, 0, 0] as [number, number, number], y: [0, 1, 0] as [number, number, number], z: [0, 0, 1] as [number, number, number] }, radius: fixture.radius, lower: fixture.lower, upper: fixture.upper } } };
  });
  stock.updateMatrixWorld(true);
  return [tools[0]!, { model: stock, hasBrep: true, exactGlb: new Uint8Array([1]), exactBox: { size, frame: stock } }, tools[1]!];
}

function proof() {
  const edges = [0], owners = [0], segments = [0, 0, 0, fixture.size[0]!, 0, 0];
  for (const [source, [x, y]] of fixture.centers.entries()) for (const [cap, z] of [0, fixture.size[2]!].entries()) {
    const ring = fixture.rimProfile.map(([u, v]) => [x! + fixture.radius * u!, y! + fixture.radius * v!, z]);
    for (const [at, vertex] of ring.entries()) {
      edges.push(1 + 2 * source + cap);
      owners.push(source + 1);
      segments.push(...vertex, ...ring[(at + 1) % ring.length]!);
    }
  }
  return { certificate: { family: "multi-bore", solidLabel: "1", cutterCount: 2 },
    labels: { faces: [0, 1, 2].map(id => ({ id, label: String(10 + id) })), edges: [0, 1, 2, 3, 4].map(id => ({ id, label: String(20 + id) })) },
    positions: new Float32Array([0, 0, 0, 6, 0, 0, 0, 4, 0, 1, 2, 0, 1, 2, 2, 2, 2, 0, 4, 2, 0, 4, 2, 2, 5, 2, 0]),
    normals: new Float32Array([0, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0]),
    indices: new Uint32Array([0, 1, 2, 3, 4, 5, 6, 7, 8]), faceIds: new Uint32Array([0, 1, 2]), triangleSources: new Uint8Array([0, 1, 2]),
    edgePositions: Float32Array.from(segments),
    edgeIds: Uint32Array.from(edges), edgeSources: Uint8Array.from(owners), edgeFeatures: new Uint8Array(edges.length).fill(1), edgeSeams: new Uint8Array(edges.length), vertexIds: new Uint32Array([0, 1, 2, 3, 4, 5, 6, 7, 8]) };
}

test("certified multiple bores retain each source material, opacity, layer and ordinal", async () => {
  const input = sources(), materials = input.map(source => (source.model.children[0] as THREE.Mesh).material); let calls = 0;
  const [cut] = await prepareCutModels(input, new Slices(), undefined, async request => {
    calls++; expect(request.cutters.map(tool => [tool.relativeTransform[3], tool.relativeTransform[7], tool.relativeTransform[11]])).toEqual(fixture.centers);
    return proof() as never;
  });
  try {
    expect(calls).toBe(1); expect(cut!.cutAccuracy).toBeUndefined();
    expect(cut!.model.children.map(child => child.userData[ICON_CUTTER_SOURCE] ?? null)).toEqual(fixture.owners);
    expect(cut!.model.children.map(child => (child as THREE.Mesh).material)).toEqual([materials[1], materials[0], materials[2]]);
    expect(cut!.cutLinework!.edges.map(edge => edge.layer)).toEqual(["Stock", "First", "First", "Second", "Second"]);
    expect(cut!.cutLinework!.edges.slice(1).map(edge => edge.curve.kind === "ellipse" && edge.curve.center)).toEqual([
      [1.5, 2, 0], [1.5, 2, 2], [4.5, 2, 0], [4.5, 2, 2],
    ]);
  } finally { cut?.dispose?.(); }
});

test("missing cutter proof and source mutation fall back to approximate mesh", async () => {
  for (const mutate of [false, true]) {
    const input = sources();
    const [cut] = await prepareCutModels(input, new Slices(), undefined, async () => {
      const result = proof();
      if (mutate) input[0]!.model.position.x += .1;
      else result.edgeSources[result.edgeSources.length - 1] = 1;
      return result as never;
    });
    try { expect(cut!.cutAccuracy).toBe("mesh"); expect(cut!.cutLinework).toBeUndefined(); } finally { cut?.dispose?.(); }
  }
});

test("an attributed rim at the wrong cap cannot become analytic linework", async () => {
  const [cut] = await prepareCutModels(sources(), new Slices(), undefined, async () => {
    const result = proof();
    const offset = result.edgeIds.indexOf(2) * 6;
    result.edgePositions[offset + 2] = 0;
    result.edgePositions[offset + 5] = 0;
    return result as never;
  });
  try { expect(cut!.cutAccuracy).toBe("mesh"); expect(cut!.cutLinework).toBeUndefined(); }
  finally { cut?.dispose?.(); }
});

test("an attributed circle needs complete, nonoverlapping rim segments before it becomes an ellipse", async () => {
  for (const repeated of [false, true]) {
    const [cut] = await prepareCutModels(sources(), new Slices(), undefined, async () => {
      const result = proof();
      if (repeated) {
        result.edgePositions.copyWithin(result.edgePositions.length - 6, result.edgePositions.length - 12, result.edgePositions.length - 6);
        return result as never;
      }
      return { ...result, edgePositions: result.edgePositions.slice(0, -6), edgeIds: result.edgeIds.slice(0, -1),
        edgeSources: result.edgeSources.slice(0, -1), edgeFeatures: result.edgeFeatures.slice(0, -1), edgeSeams: result.edgeSeams.slice(0, -1) } as never;
    });
    try { expect(cut!.cutAccuracy).toBe("mesh"); expect(cut!.cutLinework).toBeUndefined(); }
    finally { cut?.dispose?.(); }
  }
});

test("overlapping and nonparallel cutters do not enter the native multi-bore route", async () => {
  for (const overlap of [true, false]) {
    const input = sources();
    if (overlap) input[2]!.model.position.x = fixture.centers[0]![0]! + fixture.radius;
    else input[2]!.model.rotation.x = Math.PI / 2;
    input[2]!.model.updateMatrixWorld(true);
    let calls = 0;
    const [cut] = await prepareCutModels(input, new Slices(), undefined, async () => { calls++; return proof() as never; });
    try { expect(calls).toBe(0); expect(cut!.cutAccuracy).toBe("mesh"); } finally { cut?.dispose?.(); }
  }
});

test("the multiple cutter fallback agrees with Manifold volume", async () => {
  const [cut] = await prepareCutModels(sources(), new Slices());
  const wasm = await loadManifold(); wasm.setup();
  const stock = wasm.Manifold.cube(fixture.size as [number, number, number]);
  const tools = fixture.centers.map(center => wasm.Manifold.cylinder(fixture.upper - fixture.lower, fixture.radius, fixture.radius, 64, true).translate(center as [number, number, number]));
  const first = stock.subtract(tools[0]!), expected = first.subtract(tools[1]!);
  try {
    cut!.model.updateMatrixWorld(true);
    let volume = 0;
    cut!.model.traverse(object => {
      if (!(object instanceof THREE.Mesh)) return;
      const positions = object.geometry.getAttribute("position"), indices = object.geometry.getIndex();
      const vertex = (at: number) => new THREE.Vector3().fromBufferAttribute(positions, indices?.getX(at) ?? at).applyMatrix4(object.matrixWorld);
      for (let at = 0; at < (indices?.count ?? positions.count); at += 3) volume += vertex(at).dot(vertex(at + 1).cross(vertex(at + 2))) / 6;
    });
    expect(Math.abs(volume)).toBeCloseTo(expected.volume(), 4);
  } finally { cut?.dispose?.(); expected.delete(); first.delete(); tools.forEach(tool => tool.delete()); stock.delete(); }
});

test("indexed preview preserves shared vertices and drawing linework per owner", async () => {
  const preview = proof();
  preview.positions = new Float32Array([...preview.positions, ...fixture.indexed.positions]);
  preview.normals = new Float32Array([...preview.normals, ...fixture.indexed.normals]);
  preview.vertexIds = new Uint32Array([...preview.vertexIds, 9, 10, 11]);
  preview.indices = new Uint32Array(fixture.indexed.indices);
  preview.faceIds = new Uint32Array(fixture.indexed.faceIds);
  preview.triangleSources = new Uint8Array(fixture.indexed.triangleSources);
  const [cut] = await prepareCutModels(sources(), new Slices(), undefined, async () => preview as never);
  try {
    expect(cut!.cutAccuracy).toBeUndefined();
    expect(cut!.cutLinework!.edges.map(edge => edge.curve.kind)).toEqual(["line", "ellipse", "ellipse", "ellipse", "ellipse"]);
    for (const [owner, child] of cut!.model.children.entries()) {
      const geometry = (child as THREE.Mesh).geometry, position = geometry.getAttribute("position"), normal = geometry.getAttribute("normal");
      expect(position.count).toBe(4); expect(normal.count).toBe(4);
      expect(Array.from(geometry.getIndex()!.array)).toEqual(fixture.indexed.localIndices);
      expect(Array.from(position.array)).toEqual([...preview.positions.slice(owner * 9, owner * 9 + 9), ...fixture.indexed.positions.slice(owner * 3, owner * 3 + 3)]);
      expect(Array.from(normal.array)).toEqual([...preview.normals.slice(owner * 9, owner * 9 + 9), ...fixture.indexed.normals.slice(owner * 3, owner * 3 + 3)]);
      geometry.computeBoundingBox();
      const expected = new THREE.Box3().setFromBufferAttribute(position as THREE.BufferAttribute);
      expect(geometry.boundingBox!.equals(expected)).toBe(true);
    }
  } finally { cut?.dispose?.(); }
});
