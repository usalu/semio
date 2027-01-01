import { expect, test } from "bun:test";
import { Document, NodeIO } from "@gltf-transform/core";
import fixture from "../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/glb-accessors.json";
import { assertSelectedAssemblyTriangle } from "./🧪️browser-assembly-geometry.ts";

const pose = { worldPosition: [2, 3, 4], rotation: [0, 0, Math.SQRT1_2, Math.SQRT1_2], scale: [2, 3, 4] };
const selected = [0, 0, 0, 1, 0, 0, 0, 2, 1];
const previous = [1, 1, 1, 2, 1, 1, 1, 1, 2];
const yUp = [[2, 4, -3], [2, 4, -5], [5, 12, -3]];
const zUp = [[2, 3, 4], [2, 5, 4], [5, 3, 12]];
const earlierYUp = [[5, 8, -5], [5, 8, -7], [8, 8, -5]];
const outsider = [[50, 50, 50], [51, 50, 50], [50, 51, 50]];
const text = (value: string) => new TextEncoder().encode(value);

function obj(...triangles: number[][][]) {
  const vertices = triangles.flat().map(point => "v " + point.join(" ")).join("\n");
  const faces = triangles.map((_, index) => "f " + [1, 2, 3].map(offset => offset + index * 3).join(" ")).join("\n");
  return text(vertices + "\n" + faces + "\n");
}

test("independent OBJ parser checks placed faces alongside unrelated pieces", async () => {
  await assertSelectedAssemblyTriangle("obj", obj(outsider, [...yUp].reverse()), pose, selected, previous);
  await expect(assertSelectedAssemblyTriangle("obj", obj(yUp, earlierYUp), pose, selected, previous)).rejects.toThrow("must omit");
  await expect(assertSelectedAssemblyTriangle("obj", obj(outsider, earlierYUp), pose, selected, previous)).rejects.toThrow("must contain");
  await expect(assertSelectedAssemblyTriangle("obj", obj(yUp, yUp), pose, selected, previous)).rejects.toThrow("must contain one face");
});

test("independent GLB parser follows mesh node transforms", async () => {
  const doc = new Document();
  const buffer = doc.createBuffer();
  const position = doc.createAccessor().setBuffer(buffer).setType("VEC3")
    .setArray(new Float32Array([0, 0, 0, 0, 0, -2, 3, 8, 0]));
  const mesh = doc.createMesh().addPrimitive(doc.createPrimitive().setAttribute("POSITION", position));
  const node = doc.createNode().setMesh(mesh).setTranslation([2, 4, -3]);
  doc.createScene().addChild(node);
  await assertSelectedAssemblyTriangle("glb", await new NodeIO().writeBinary(doc), pose, selected, previous);
});

test("independent PLY and STL parsers check Z-up and millimetre geometry", async () => {
  const ply = text([
    "ply", "format ascii 1.0", "element vertex 3", "property float x", "property float y", "property float z",
    "element face 1", "property list uchar int vertex_indices", "end_header",
    ...zUp.map(point => point.join(" ")), "3 0 1 2", "",
  ].join("\n"));
  const stl = text([
    "solid retained", "facet normal 0 0 0", "outer loop",
    ...zUp.map(point => "vertex " + point.map(coordinate => coordinate * 1000).join(" ")),
    "endloop", "endfacet", "endsolid retained", "",
  ].join("\n"));
  await assertSelectedAssemblyTriangle("ply", ply, pose, selected, previous);
  await assertSelectedAssemblyTriangle("stl", stl, pose, selected, previous);
});


test("independent GLB parser confirms indexed positions from the neutral byte span fixture", async () => {
  const mesh = Uint8Array.from(Buffer.from(fixture.glbHex, "hex"));
  const doc = await new NodeIO().readBinary(mesh);
  const primitive = doc.getRoot().listMeshes()[0].listPrimitives()[0];
  const [positions, indices] = fixture.expected;
  const span = (range: typeof positions) => new DataView(mesh.buffer, fixture.binOffset + range.offset, range.length);
  const vertexBytes = span(positions);
  const indexBytes = span(indices);
  const vertices = Array.from({ length: positions.count }, (_, vertex) =>
    Array.from({ length: 3 }, (_, axis) => vertexBytes.getFloat32(vertex * positions.stride + axis * 4, true)),
  ).flat();
  const triangles = Array.from({ length: indices.count }, (_, index) =>
    indexBytes.getUint16(index * indices.stride, true),
  );
  expect(vertices).toEqual(Array.from(primitive.getAttribute("POSITION")!.getArray()!));
  expect(triangles).toEqual(Array.from(primitive.getIndices()!.getArray()!));
  expect(triangles).toEqual([0, 1, 2]);
  expect(vertices).toEqual([0, 0, 0, 1, 0, 0, 0, 1, 0]);
});
