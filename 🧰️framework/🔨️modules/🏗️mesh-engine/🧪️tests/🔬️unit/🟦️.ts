import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv/dist/2020";
import { BufferGeometry, Float32BufferAttribute, ShapeUtils, Vector2, Vector3 } from "three";
import Manifold from "manifold-3d";

test("original attributed mesh fixture agrees with independent metadata publication", () => {
  const base = join(import.meta.dir, "../🧫️fixtures/🧹️metadata");
  const fixture = JSON.parse(readFileSync(join(base, "🔣️.json"), "utf8"));
  const schema = JSON.parse(readFileSync(join(base, "🧬️schema/🔣️.json"), "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const mesh = fixture.mesh;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(mesh.positions, 3));
  geometry.setAttribute("normal", new Float32BufferAttribute(mesh.normals, 3));
  geometry.setIndex(mesh.indices);
  geometry.userData = { attributes: mesh.attributes, materials: mesh.materials, textures: mesh.textures };
  const wire = JSON.parse(JSON.stringify(geometry.toJSON()));
  for (const field of ["attributes", "materials", "textures"]) expect(wire.userData[field]).toEqual(mesh[field]);
  expect(geometry.getAttribute("position").count).toBe(1);
  geometry.dispose();
});


test("independent JSON export of authored polygons retains native binary32 widths and asset bytes",()=>{
  const law=JSON.parse(readFileSync(join(import.meta.dir, "../../🚪️io/🧪️tests/🧫️fixtures/🔣️.json"),"utf8")).authoredJson;
  const source=structuredClone(law.source);
  const geometry=new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(source.vertices.flat(),3));
  source.textures.tex.bytes=Array.from({length:law.textureRepeat},()=>source.textures.tex.bytes).flat();
  const decoded=JSON.parse(JSON.stringify(source));
  expect(decoded.vertices[0][0]).toBe(law.coordinate);
  expect(Math.fround(decoded.vertices[0][0])).toBe(geometry.getAttribute("position").getX(0));
  for(const key of ["faces","attributes","materials","surface"])expect(decoded[key]).toEqual(law.source[key]);
  expect(decoded.textures.tex.bytes).toHaveLength(1536);
  expect(decoded.textures.tex.bytes.slice(-3)).toEqual(law.source.textures.tex.bytes);
});

type Corner = [number, number, number];

/** 📐️ Orthonormal in-plane coordinates of a face, taken from the area-weighted normal of its outer ring. */
function planar(outer: Corner[]): (ring: Corner[]) => Vector2[] {
  const points = outer.map((p) => new Vector3(...p));
  const normal = points.slice(1, -1).reduce((sum, p, i) => sum.add(p.clone().sub(points[0]!).cross(points[i + 2]!.clone().sub(points[0]!))), new Vector3());
  const u = points[1]!.clone().sub(points[0]!).normalize();
  const v = normal.normalize().cross(u);
  return (ring) => ring.map((p) => new Vector2(new Vector3(...p).dot(u), new Vector3(...p).dot(v)));
}

/** 🔺️ Triangle count and covered area of three's earcut over the projected face. */
function earcut(outer: Corner[], holes: Corner[][]): { triangles: number; area: number } {
  const flat = planar(outer);
  const contour = flat(outer);
  const inner = holes.map(flat);
  const faces = ShapeUtils.triangulateShape(contour, inner);
  const all = [...contour, ...inner.flat()];
  return { triangles: faces.length, area: faces.reduce((sum, face) => sum + Math.abs(ShapeUtils.area(face.map((index) => all[index]!))), 0) };
}

const faceFixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🔺️face-triangulation/🔣️.json"), "utf8"));

test("three earcut agrees with the face triangulation fixture", () => {
  for (const row of faceFixture.faces) {
    const result = earcut(row.outer, row.holes);
    expect(result.triangles).toBe(row.triangles);
    expect(result.area).toBeCloseTo(row.area, 9);
  }
  for (const row of faceFixture.obj.filter((entry: { refusal?: string }) => entry.refusal === undefined)) {
    const lines: string[][] = row.text.trim().split("\n").map((line: string) => line.split(" "));
    const vertices = lines.filter((line) => line[0] === "v").map((line) => line.slice(1).map(Number) as Corner);
    const results = lines.filter((line) => line[0] === "f").map((line) => line.slice(1).map((index) => vertices[Number(index) - 1]!))
      .filter((face) => new Vector3(...face[1]!).sub(new Vector3(...face[0]!)).cross(new Vector3(...face.at(-1)!).sub(new Vector3(...face[0]!))).length() > 0)
      .map((face) => earcut(face, []));
    expect(results.reduce((sum, result) => sum + result.triangles, 0)).toBe(row.triangles);
    expect(results.reduce((sum, result) => sum + result.area, 0)).toBeCloseTo(row.area, 9);
  }
});

test("manifold-3d confirms the self-intersections behind the refused faces", async () => {
  const solid = await Manifold();
  solid.setup();
  for (const row of faceFixture.refusals.filter((entry: { refusal: string }) => entry.refusal === "selfIntersecting")) {
    const outline = row.outer.map((p: Corner) => [p[0], p[1]] as [number, number]);
    const known = new Set(outline.map((p: number[]) => p.join()));
    expect(new solid.CrossSection([outline], "EvenOdd").toPolygons().flat().some((p) => !known.has(p.join()))).toBe(true);
  }
});
