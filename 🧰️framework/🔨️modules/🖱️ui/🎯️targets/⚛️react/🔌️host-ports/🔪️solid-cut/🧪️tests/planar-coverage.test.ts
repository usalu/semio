/** 🧪️ Exercises mesh support for authored polyhedra in neutral coordinates. */
import { expect, test } from "bun:test";
import { Box3, BoxGeometry, BufferGeometry, Float32BufferAttribute, Group, Mesh, MeshBasicMaterial, Vector3 } from "three";
import { projectPolyhedronMesh, type CoverTriangle } from "../🔷️planar-mesh/🟦️.ts";
import { prepareCutModels, type PlacedCutModel } from "../🧩️placed/🟦️.ts";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import fixture from "./planar-coverage.json";

type Point = [number, number, number];

const vertices = fixture.vertices.map(([x, y, z]): Point => [x!, y!, z!]);
const triangles = fixture.faces.map(([a, b, c]): CoverTriangle => [vertices[a!]!, vertices[b!]!, vertices[c!]!]);
function certify(tessellation: readonly CoverTriangle[]) {
  const bounds = new Box3().setFromPoints(tessellation.flatMap(triangle => triangle.map(point => new Vector3(...point))));
  return {
    faces: tessellation.map(([a, b, c]) => ({
      ring: [a, b, c], normal: new Vector3(...b).sub(new Vector3(...a)).cross(new Vector3(...c).sub(new Vector3(...a))).normalize().toArray(),
    })),
    min: bounds.min.toArray(),
    max: bounds.max.toArray(),
    tolerance: 1e-9,
  };
}

const midpoint = (a: Point, b: Point) => new Vector3(...a).lerp(new Vector3(...b), 0.5).toArray();
function subdivide([a, b, c]: CoverTriangle): CoverTriangle[] {
  const ab = midpoint([...a], [...b]), bc = midpoint([...b], [...c]), ca = midpoint([...c], [...a]);
  return [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]];
}

for (const example of fixture.examples) test(example.name, () => {
  const [dx, dy, dz] = fixture.translation;
  const roundedMesh = ["roundoff", "roundedSubdivision", "counterfeit"].includes(example.edit);
  const authored = roundedMesh ? triangles.map(([a,b,c]): CoverTriangle => {
    const translated = ([x,y,z]: readonly [number,number,number]): Point => [x + dx!, y + dy!, z + dz!];
    return [translated(a), translated(b), translated(c)];
  }) : triangles;
  const boundary = certify(authored);
  let mesh = [...authored];
  if (example.edit === "subdivide") mesh = mesh.flatMap(subdivide);
  if (example.edit === "roundedSubdivision") mesh = mesh.flatMap(subdivide).flatMap(([a, b, c]) => {
    const centre = new Vector3(...a).add(new Vector3(...b)).add(new Vector3(...c)).divideScalar(3).toArray();
    return [[a, b, centre], [b, c, centre], [c, a, centre]];
  });
  const rounded = ([x, y, z]: CoverTriangle[number]): Point => [Math.fround(x), Math.fround(y), Math.fround(z)];
  if (roundedMesh) mesh = mesh.map(([a, b, c]) => [rounded(a), rounded(b), rounded(c)]);
  if (example.edit === "counterfeit") {
    const [a, b, c] = mesh[0]!;
    const bits = new DataView(new ArrayBuffer(4));
    bits.setFloat32(0, a[0]);
    bits.setUint32(0, bits.getUint32(0) + 1);
    mesh[0] = [[bits.getFloat32(0), a[1], a[2]], b, c];
  }
  if (example.edit === "remove") mesh.pop();
  if (example.edit === "duplicate") mesh[0] = mesh[1]!;
  if (example.edit === "reverse") mesh[0] = [mesh[0]![0], mesh[0]![2], mesh[0]![1]];
  if (example.edit === "move") mesh[0] = [[0.12, 0.18, 0.03], mesh[0]![1], mesh[0]![2]];
  if (example.edit === "overlap") mesh.push(subdivide(mesh[0]!)[0]!);
  const proof = projectPolyhedronMesh(boundary, mesh);
  let result = proof.next();
  while (!result.done) result = proof.next();
  expect(Boolean(result.value)).toBe(example.accepted);
  if (result.value) {
    const volume = result.value.reduce((sum, [a, b, c]) => sum + new Vector3(...a).dot(new Vector3(...b).cross(new Vector3(...c))) / 6, 0);
    expect(volume).toBeCloseTo(fixture.volume, 12);
    if (example.edit === "roundoff") expect(result.value).toEqual(authored);
  }
});

test("a mirrored verified polyhedron removes the expected volume from mesh stock", async () => {
  const shape = fixture.volumeCase;
  const stock = new Group(), tool = new Group(), frame = new Group();
  const stockGeometry = new BoxGeometry(shape.stock, shape.stock, shape.stock);
  const toolGeometry = new BufferGeometry();
  toolGeometry.setAttribute("position", new Float32BufferAttribute(triangles.flat(2), 3));
  const stockMaterial = new MeshBasicMaterial(), toolMaterial = new MeshBasicMaterial();
  stock.add(new Mesh(stockGeometry, stockMaterial));
  frame.add(new Mesh(toolGeometry, toolMaterial));
  tool.add(frame);
  tool.position.fromArray(shape.translation);
  tool.scale.fromArray(shape.scale);
  const [cut] = await prepareCutModels<PlacedCutModel>([
    { model: stock }, { model: tool, role: "cutter", hasBrep: true, polyhedron: { band: certify(triangles), frame } },
  ], new Slices());
  try {
    cut!.model.updateMatrixWorld(true);
    let volume = 0;
    for (const part of cut!.model.children as Mesh[]) {
      const positions = part.geometry.getAttribute("position");
      const at = (index: number) => new Vector3().fromBufferAttribute(positions, index).applyMatrix4(part.matrixWorld);
      for (let index = 0; index < positions.count; index += 3) volume += at(index).dot(at(index + 1).cross(at(index + 2))) / 6;
    }
    expect(volume).toBeCloseTo(shape.stock ** 3 - shape.removed, 5);
    expect(cut!.model.children.some(part => (part as Mesh).material === toolMaterial)).toBe(true);
  } finally {
    cut!.dispose?.();
    stockGeometry.dispose();
    toolGeometry.dispose();
    stockMaterial.dispose();
    toolMaterial.dispose();
  }
});
