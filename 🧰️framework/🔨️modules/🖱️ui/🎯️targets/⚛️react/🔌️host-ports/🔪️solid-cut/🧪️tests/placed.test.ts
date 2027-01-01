/** 🧪️ Converts Boolean faces back into hosted drawable meshes. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import diagnosticSchema from "../../../../../🎨️styling/🌓️theme/🧊️icon-render/🧬️diagnostic.schema.json";
import fallbackCases from "./bore-fallback.json";
import { Box3, BoxGeometry, CylinderGeometry, Group, Matrix3, Mesh, MeshStandardMaterial, Object3D, PlaneGeometry, SphereGeometry, Texture, Vector3 } from "three";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { ICON_SOURCE_LAYER } from "../../🖋️drawing/🗂️layers/🟦️.ts";
import { boxBoreDifference } from "../🧩️placed/box-bore.ts";
import { prepareCutModels, type PlacedCutModel } from "../🧩️placed/🟦️.ts";
import type { CutPoint } from "../🟦️.ts";
import boxProof from "./box.json";
import boreProof from "./bore.json";
import { generateBoxBore } from "../🕳️box-bore/🟦️.ts";

function box(name: string, width: number, height: number, depth: number) {
  const model = new Group();
  const material = new MeshStandardMaterial({ map: new Texture() });
  const mesh = new Mesh(new BoxGeometry(width, height, depth), material);
  mesh.userData[ICON_SOURCE_LAYER] = name;
  model.add(mesh);
  return { model, material };
}

test("a placed mesh cutter disappears as an object and supplies only generated interior surface geometry", async () => {
  const stock = box("Stock", 4, 4, 4), cutter = box("Hole", 2, 2, 6);
  stock.model.position.x = 100_000;
  cutter.model.position.x = 100_000;
  const remote = box("Remote", 4, 4, 4);
  remote.model.position.x = -100_000;
  const result = await prepareCutModels<PlacedCutModel>([
    { model: stock.model }, { model: cutter.model, role: "cutter" }, { model: remote.model },
  ], new Slices());
  expect(result).toHaveLength(2);
  expect(result[1]!.model).toBe(remote.model);
  const cut = result[0]!;
  expect(cut.model).not.toBe(stock.model);
  expect(cut.model).not.toBe(cutter.model);
  const parts: Mesh[] = [];
  cut.model.traverse((object) => { if (object instanceof Mesh) parts.push(object); });
  const interior = parts.find((part) => part.userData[ICON_SOURCE_LAYER] === "Hole")!;
  expect(interior.material).toBe(cutter.material);
  expect(interior.geometry.getAttribute("uv").count).toBe(interior.geometry.getAttribute("position").count);
  const book = interior.geometry.getAttribute("position");
  for (let i = 0; i < book.count; i++) expect(Math.abs(book.getZ(i) + interior.position.z)).toBeLessThanOrEqual(2);
  cut.dispose?.();
});

test("a failed cutter retires only geometry owned by that preparation", async () => {
  const retained = box("Remote", 4, 4, 4);
  retained.model.position.x = -100;
  let retired = false;
  const stock = box("Stock", 4, 4, 4);
  const cutter = new Group();
  cutter.add(new Mesh(new PlaneGeometry(4, 4).rotateX(Math.PI / 4)));
  try {
    await expect(prepareCutModels([
      { model: retained.model, dispose: () => { retired = true; } },
      { model: stock.model },
      { model: cutter, role: "cutter" },
    ], new Slices())).rejects.toThrow("closed triangle mesh");
    expect(retired).toBe(false);
  } finally {
    (cutter.children[0] as Mesh).geometry.dispose();
  }
});

test("a fully removed subject has no geometry for later cutters to inspect", async () => {
  const stock = box("Stock", 4, 4, 4);
  const tool = box("Complete removal", 4, 4, 4);
  const later = new Group();
  later.add(new Mesh(new PlaneGeometry(4, 4).rotateX(Math.PI / 4)));
  try {
    const result = await prepareCutModels<PlacedCutModel>([
      { model: stock.model },
      { model: tool.model, role: "cutter" },
      { model: later, role: "cutter" },
    ], new Slices());
    expect(result[0]!.model.children).toHaveLength(0);
    result[0]!.dispose?.();
  } finally {
    (later.children[0] as Mesh).geometry.dispose();
  }
});

test("surviving stock and exposed cutter walls retain transformed vertex normals", async () => {
  const stock = box("Stock", 4, 4, 4), cutter = box("Tool", 2, 2, 6);
  stock.model.scale.set(2, 1, 0.8);
  const stockMesh = stock.model.children[0] as Mesh;
  const sourceNormals = stockMesh.geometry.getAttribute("normal");
  const authored = new Vector3(1, 0, 0.25).normalize();
  for (let index = 0; index < sourceNormals.count; index++) sourceNormals.setXYZ(index, ...authored.toArray());
  const [cut] = await prepareCutModels<PlacedCutModel>([
    { model: stock.model }, { model: cutter.model, role: "cutter" },
  ], new Slices());
  try {
    const expected = authored.clone().applyNormalMatrix(new Matrix3().getNormalMatrix(stockMesh.matrixWorld));
    const surviving = cut!.model.children.find((part) => part.userData[ICON_SOURCE_LAYER] === "Stock") as Mesh;
    const wall = cut!.model.children.find((part) => part.userData[ICON_SOURCE_LAYER] === "Tool") as Mesh;
    const normals = surviving.geometry.getAttribute("normal");
    for (let index = 0; index < normals.count; index++) {
      expect(new Vector3().fromBufferAttribute(normals, index).distanceTo(expected)).toBeLessThan(1e-6);
    }
    cut!.model.updateMatrixWorld(true);
    const wallPositions = wall.geometry.getAttribute("position");
    const wallNormals = wall.geometry.getAttribute("normal");
    for (let index = 0; index < wallNormals.count; index++) {
      const point = new Vector3().fromBufferAttribute(wallPositions, index).applyMatrix4(wall.matrixWorld);
      const normal = new Vector3().fromBufferAttribute(wallNormals, index).transformDirection(wall.matrixWorld);
      expect(normal.dot(new Vector3(point.x, point.y, 0))).toBeCloseTo(-1);
    }
  } finally { cut!.dispose?.(); }
});

test("a proven box enters subtraction only through its matching attachment frame and triangles", async () => {
  const size: CutPoint = [boxProof.size[0]!, boxProof.size[1]!, boxProof.size[2]!];
  const subject = box("Stock", ...size), tool = box("Cutter", 2, 2, 12);
  const mesh = subject.model.children[0] as Mesh;
  mesh.geometry.translate(size[0] / 2, size[1] / 2, size[2] / 2);
  const frame = new Group();
  frame.add(mesh);
  subject.model.add(frame);
  subject.model.scale.x = -1;
  tool.model.position.set(-2, 3, 4);
  const input = {
    model: subject.model, hasBrep: true, exactBox: { size, frame },
  };
  const cutters = [{ model: tool.model, role: "cutter" as const }];
  const [cut] = await prepareCutModels<PlacedCutModel>([input, ...cutters], new Slices());
  try {
    expect(cut!.model).not.toBe(subject.model);
    expect(cut!.hasBrep).toBe(false);
    expect(cut!.exactBox).toBeUndefined();
    cut!.model.updateMatrixWorld(true);
    let volume = 0;
    for (const part of cut!.model.children as Mesh[]) {
      const positions = part.geometry.getAttribute("position");
      const at = (index: number) => new Vector3().fromBufferAttribute(positions, index).applyMatrix4(part.matrixWorld);
      for (let index = 0; index < positions.count; index += 3) volume += at(index).dot(at(index + 1).cross(at(index + 2))) / 6;
    }
    expect(volume).toBeCloseTo(size[0] * size[1] * size[2] - 4 * size[2]);
  } finally { cut!.dispose?.(); }
  mesh.position.x = 0.125;
  await expect(prepareCutModels([input, ...cutters], new Slices())).rejects.toThrow("attachment frame");
  mesh.position.x = 0;
  mesh.geometry.setDrawRange(3, Infinity);
  await expect(prepareCutModels([input, ...cutters], new Slices())).rejects.toThrow("match its analytic box");
});

test("an unsupported B-rep cannot use its fallback mesh to prove separation", async () => {
  const subject = box("Stock", 4, 4, 4), cutter = box("Tool", 2, 2, 2);
  cutter.model.position.x = 100;
  const tool = { model: cutter.model, role: "cutter" as const };
  for (const models of [[{ model: subject.model, hasBrep: true }, tool], [{ model: subject.model }, { ...tool, hasBrep: true }]]) {
    const [result] = await prepareCutModels<PlacedCutModel>(models, new Slices());
    try {
      expect(result!.cutAccuracy).toBe("mesh");
      expect(result!.hasBrep).toBe(false);
      expect(new Box3().setFromObject(result!.model).getSize(new Vector3()).toArray()).toEqual([4, 4, 4]);
    } finally { result!.dispose?.(); }
  }
});

test("later cutters only qualify against the remaining stock", async () => {
  const { stock, first, later, remainingMaxX } = boxProof.orderedCutterBounds;
  const subject = box("Stock", stock[0]!, stock[1]!, stock[2]!);
  const tool = box("First", first.size[0]!, first.size[1]!, first.size[2]!);
  tool.model.position.x = first.x;
  const curved = box("Later", 2 * later.radius, 2 * later.radius, 1);
  const frame = new Group();
  frame.add(curved.model.children[0]!);
  curved.model.add(frame);
  curved.model.position.x = later.x;
  const [cut] = await prepareCutModels<PlacedCutModel>([
    { model: subject.model },
    { model: tool.model, role: "cutter" },
    { model: curved.model, role: "cutter", hasBrep: true, cylinder: { frame, band: {
      frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] },
      radius: later.radius, lower: -0.5, upper: 0.5,
    } } },
  ], new Slices());
  try {
    expect(new Box3().setFromObject(cut!.model).max.x).toBe(remainingMaxX);
  } finally { cut!.dispose?.(); }
});

test("cutter operands recognize mesh flags across Three.js instance boundaries", async () => {
  const subject = box("Stock", 4, 4, 4), cutter = box("Tool", 2, 2, 6);
  const prototype = Object.create(Object3D.prototype, Object.getOwnPropertyDescriptors(Mesh.prototype));
  for (const { model } of [subject, cutter]) {
    const mesh = model.children[0]!;
    Object.setPrototypeOf(mesh, prototype);
    expect(mesh instanceof Mesh).toBe(false);
  }
  const [cut] = await prepareCutModels<PlacedCutModel>([{ model: subject.model }, { model: cutter.model, role: "cutter" }], new Slices());
  try {
    expect(cut!.model.children.some(part => part.userData[ICON_SOURCE_LAYER] === "Tool")).toBe(true);
  } finally { cut!.dispose?.(); }
});


test("the placed bore renders certified worker faces with the originating stock and cutter styles", async () => {
  const xyz = (value: (axis: number) => number): CutPoint => [value(0), value(1), value(2)];
  const size = xyz(axis => boreProof.upper[axis]! - boreProof.lower[axis]!);
  const position = xyz(axis => boreProof.center[axis]! - boreProof.lower[axis]!);
  const stock = box("Stock", ...size);
  (stock.model.children[0] as Mesh).geometry.translate(size[0] / 2, size[1] / 2, size[2] / 2);
  stock.material.map?.dispose();
  stock.material.map = null;
  const cutter = new Group();
  cutter.position.set(...position);
  const toolLength = boreProof.max - boreProof.min;
  const toolMaterial = new MeshStandardMaterial({ color: "red" });
  const toolGeometry = new CylinderGeometry(boreProof.radius, boreProof.radius, toolLength, 64).rotateX(Math.PI / 2);
  cutter.add(new Mesh(toolGeometry, toolMaterial));
  const stockBytes = new Uint8Array(28), toolBytes = new Uint8Array(28).fill(1);
  const sources: PlacedCutModel[] = [{ model: stock.model, exactGlb: stockBytes, exactBox: { size, frame: stock.model } }, {
    model: cutter, role: "cutter", exactGlb: toolBytes, cylinder: { frame: cutter, band: {
      frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, radius: boreProof.radius,
      lower: boreProof.min, upper: boreProof.max,
    } },
  }];
  const baked = await new Slices().drain(generateBoxBore({ lower: [0, 0, 0], upper: size }, {
    center: position, axis: 2, radius: boreProof.radius, min: position[2] + boreProof.min, max: position[2] + boreProof.max,
  }, { maxAngle: Math.PI / 64, maxTriangles: 40_000 }));
  const normals = new Float32Array(baked.positions.length);
  for (let at = 1; at < normals.length; at += 3) normals[at] = 1;
  const nativeIndices = new Uint32Array([...baked.subjectIndices, ...baked.cutterIndices]);
  const triangleSources = new Uint8Array(nativeIndices.length / 3).fill(1, baked.subjectIndices.length / 3);
  const nativePreview = (family: "bore" | "orthogonal") => ({
    positions: new Float32Array(baked.positions), normals, indices: nativeIndices, triangleSources, faceIds: Uint32Array.from(triangleSources),
    edgePositions: new Float32Array(), edgeIds: new Uint32Array(), edgeSeams: new Uint8Array(), vertexIds: new Uint32Array(normals.length / 3),
    certificate: { family, solidLabel: "4", cutterCount: 1 }, labels: { faces: [{ id: 0, label: "1" }, { id: 1, label: "2" }], edges: [] },
  });
  let requests = 0;
  const marks: number[] = [];
  const subjects = await prepareCutModels(sources, new Slices(), completed => marks.push(completed), async (request, options) => {
    requests++;
    options?.onProgress?.({ stage: "initialize" });
    options?.onProgress?.({ stage: "preview", completed: 1, total: 2 });
    expect(request.stock).toBe(stockBytes);
    expect(request.cutters[0]!.bytes).toBe(toolBytes);
    expect([...request.cutters[0]!.relativeTransform]).toEqual([1, 0, 0, position[0], 0, 1, 0, position[1], 0, 0, 1, position[2]]);
    return nativePreview("bore");
  });
  try {
    expect(requests).toBe(1);
    expect(marks.some(mark => mark > 0 && mark < 1)).toBe(true);
    expect(marks).toEqual([...new Set(marks)].sort((a, b) => a - b));
    expect(marks.at(-1)).toBe(1);
    const result = subjects[0]!;
    expect(result.nativeBoreFallback).toBeUndefined();
    const validate = new Ajv2020().compile(diagnosticSchema);
    expect(validate({ code: "native-bore-fallback" })).toBe(true);
    expect(validate({ code: "texture-mask-approximation" })).toBe(true);
    expect(validate({ code: "unknown" })).toBe(false);
    expect(result.boxBore?.min).toEqual([0, 0, 0]);
    expect(result.boxBore?.max).toEqual(size);
    expect(result.cutLinework?.edges).toHaveLength(2);
    const [exterior, interior] = result.model.children as Mesh[];
    expect(exterior!.material).toBe(stock.material);
    expect(interior!.material).toBe(toolMaterial);
    expect(interior!.geometry.getAttribute("normal").getY(0)).toBe(1);
    const fallback = await prepareCutModels(sources, new Slices(), undefined, async () => { throw new Error("geometry.exact-worker-failed"); });
    try {
      expect(Boolean(fallback[0]!.nativeBoreFallback)).toBe(fallbackCases.cases.find(row => row.id === "worker-refused")!.warning);
      expect(fallback[0]!.boxBore?.max).toEqual(size);
      expect(fallback[0]!.cutLinework?.edges).toHaveLength(2);
    } finally {
      fallback[0]!.dispose?.();
    }
    for (const [id, message] of [["worker-exhausted", "geometry.exact-solid-step-limit"], ["unsupported-native-placement", "geometry.exact-affine"]] as const) {
      const fallback = await prepareCutModels(sources, new Slices(), undefined, async () => { throw new Error(message); });
      try { expect(Boolean(fallback[0]!.nativeBoreFallback)).toBe(fallbackCases.cases.find(row => row.id === id)!.warning); } finally { fallback[0]!.dispose?.(); }
    }
    let missingCalls = 0;
    const missing = await prepareCutModels([{ ...sources[0]!, exactGlb: undefined }, sources[1]!], new Slices(), undefined, async () => { missingCalls++; throw Error("unexpected worker"); });
    try { expect(missingCalls).toBe(0); expect(missing[0]!.nativeBoreFallback ?? false).toBe(fallbackCases.cases.find(row => row.id === "missing-bytes")!.warning); } finally { missing[0]!.dispose?.(); }
    const unavailable = await prepareCutModels(sources, new Slices());
    try { expect(unavailable[0]!.nativeBoreFallback ?? false).toBe(fallbackCases.cases.find(row => row.id === "unavailable")!.warning); } finally { unavailable[0]!.dispose?.(); }
    const malformed = await prepareCutModels(sources, new Slices(), undefined, async () => ({ positions: new Float32Array(), normals: new Float32Array(), indices: new Uint32Array(), triangleSources: new Uint8Array(), faceIds: new Uint32Array(), edgePositions: new Float32Array(), edgeIds: new Uint32Array(), edgeSeams: new Uint8Array(), vertexIds: new Uint32Array(), certificate: { family: "bore", solidLabel: "4", cutterCount: 1 }, labels: { faces: [], edges: [] } }));
    try { expect(Boolean(malformed[0]!.nativeBoreFallback)).toBe(fallbackCases.cases.find(row => row.id === "worker-malformed")!.warning); } finally { malformed[0]!.dispose?.(); }
    const wrongFamily = await prepareCutModels(sources, new Slices(), undefined, async () => nativePreview("orthogonal"));
    try { expect(Boolean(wrongFamily[0]!.nativeBoreFallback)).toBe(fallbackCases.cases.find(row => row.id === "unexpected-family")!.warning); } finally { wrongFamily[0]!.dispose?.(); }
    const stop = new AbortController();
    await expect(prepareCutModels(sources, new Slices(stop.signal), undefined, async () => { stop.abort(); throw new Error("geometry.exact-solid-cancelled"); })).rejects.toThrow();
    await expect(prepareCutModels(sources, new Slices(), undefined, async () => { throw new Error("geometry.exact-solid-cancelled"); })).rejects.toThrow("geometry.exact-solid-cancelled");
    cutter.position.x = boreProof.radius / 2;
    stock.model.updateMatrixWorld(true);
    cutter.updateMatrixWorld(true);
    let unsupportedRequests = 0;
    expect(await boxBoreDifference(sources[0]!, sources[1]!, 1, new Slices(), undefined, async () => { unsupportedRequests++; throw new Error("unexpected worker"); })).toBeUndefined();
    expect(unsupportedRequests).toBe(0);

  } finally {
    for (const result of subjects) result.dispose?.();
    (stock.model.children[0] as Mesh).geometry.dispose();
    stock.material.dispose();
    toolGeometry.dispose();
    toolMaterial.dispose();
  }
});


test("mismatched sphere metadata falls back to mesh without claiming original exact geometry", async () => {
  const material = new MeshStandardMaterial();
  const band: NonNullable<PlacedCutModel["sphere"]>["band"] = { radius: 2, frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } };
  const models = [0, 1].map((x, index): PlacedCutModel => {
    const model = new Group(), mesh = new Mesh(new SphereGeometry(1, 16, 8), material);
    model.position.x = x; model.add(mesh); model.updateMatrixWorld(true);
    return { model, role: index ? "cutter" : "subject", hasBrep: true, exactGlb: Uint8Array.of(1, 2, 3), sphere: { frame: mesh, band } };
  });
  const [cut] = await prepareCutModels(models, new Slices());
  try {
    expect(cut!.cutAccuracy).toBe("mesh");
    expect(cut!.hasBrep).toBe(false);
    expect(cut!.exactGlb).toBeUndefined();
    expect(cut!.sphere).toBeUndefined();
    expect(cut!.sphereCavities).toBeUndefined();
    expect(cut!.model.children.length).toBeGreaterThan(0);
    expect(models[0]!.exactGlb).toEqual(Uint8Array.of(1, 2, 3));
  } finally {
    cut!.dispose?.();
    for (const model of models) (model.model.children[0] as Mesh).geometry.dispose();
    material.dispose();
  }
});
