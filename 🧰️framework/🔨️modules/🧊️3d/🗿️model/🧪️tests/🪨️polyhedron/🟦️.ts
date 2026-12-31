/** 🪨️ Authored polyhedra preserve indexed topology, signed volume and area-weighted normals. */
import { readFileSync } from "node:fs";
import { BufferGeometry, Euler, Float32BufferAttribute, Matrix4, Vector3 } from "three";
import { toCreasedNormals } from "three/addons/utils/BufferGeometryUtils.js";
import { describe, expect, it } from "vitest";
import { meshIntegrity, polyhedronExtents, polyhedronFault, tessellateSolid, validateModel, type ModelDocument, type PolyhedronSolid } from "../../🟦️.ts";
import { signedVolume } from "../🧰️support/🟦️.ts";

const data = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🪨️polyhedron/🔣️.json", import.meta.url), "utf8"));
const solid: PolyhedronSolid = { id: "fold", node: "stem", material: "leaf", kind: "polyhedron", vertices: data.vertices, triangles: data.triangles };

describe("indexed polyhedra", () => {
  it("retains the authored winding and agrees with Three.js vertex normals", () => {
    expect(polyhedronFault(solid.vertices, solid.triangles)).toBeNull();
    const mesh = tessellateSolid(solid, { chordM: .1, minSegments: 4, maxSegments: 8 });
    expect(mesh.indices).toEqual(data.triangles.flat());
    expect(meshIntegrity(mesh.positions, mesh.indices).signedVolume).toBeCloseTo(data.signedVolume, 10);
    const reference = new BufferGeometry();
    reference.setAttribute("position", new Float32BufferAttribute(data.vertices.flat(), 3));
    reference.setIndex(data.triangles.flat());
    expect(signedVolume(reference)).toBeCloseTo(data.signedVolume, 10);
    reference.computeVertexNormals();
    Array.from(reference.getAttribute("normal").array).forEach((n, i) => expect(mesh.normals[i]).toBeCloseTo(n, 6));
  });
  it("keeps the edges of a cube sharp with a crease angle and agrees with Three.js toCreasedNormals", () => {
    const vertices = Array.from({ length: 8 }, (_, i) => [i & 1, (i >> 1) & 1, (i >> 2) & 1] as [number, number, number]);
    const triangles = [[0, 2, 3], [0, 3, 1], [4, 5, 7], [4, 7, 6], [0, 1, 5], [0, 5, 4], [2, 6, 7], [2, 7, 3], [0, 4, 6], [0, 6, 2], [1, 3, 7], [1, 7, 5]] as [number, number, number][];
    const cube: PolyhedronSolid = { ...solid, vertices, triangles, creaseDeg: 30 };
    expect(polyhedronFault(vertices, triangles)).toBeNull();
    const mesh = tessellateSolid(cube, { chordM: .1, minSegments: 4, maxSegments: 8 });
    expect(mesh.positions.length / 3).toBe(24);
    expect(meshIntegrity(mesh.positions, mesh.indices).signedVolume).toBeCloseTo(1, 10);
    const source = new BufferGeometry();
    source.setAttribute("position", new Float32BufferAttribute(vertices.flat(), 3));
    source.setIndex(triangles.flat());
    const reference = toCreasedNormals(source, Math.PI / 6).getAttribute("normal");
    mesh.indices.forEach((v, i) => [reference.getX(i), reference.getY(i), reference.getZ(i)].forEach((n, k) => expect(mesh.normals[v * 3 + k]).toBeCloseTo(n, 6)));
    const smooth = tessellateSolid({ ...cube, creaseDeg: 180 }, { chordM: .1, minSegments: 4, maxSegments: 8 });
    expect(smooth.positions.length / 3).toBe(8);
  });
  it("retains outward winding when the bone frame mirrors and repeats an indexed solid", () => {
    const pair = data.mirroredPair;
    const mesh = tessellateSolid({ ...solid, transform: { scale: pair.scale, translation: pair.translation }, repeat: { count: 2, translation: pair.repeatOffset } }, { chordM: .1, minSegments: 4, maxSegments: 8 });
    const measured = meshIntegrity(mesh.positions, mesh.indices);
    expect(measured.components).toBe(pair.expectedComponents);
    expect(measured.signedVolume).toBeCloseTo(pair.expectedVolume, 10);
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(data.vertices.flat(), 3));
    geometry.setIndex(data.triangles.flat());
    geometry.applyMatrix4(new Matrix4().makeScale(pair.scale[0], pair.scale[1], pair.scale[2]));
    expect(2 * Math.abs(signedVolume(geometry))).toBeCloseTo(measured.signedVolume, 8);
  });

  it("measures a thin panel in its own frame after a compound Three.js rotation", () => {
    const { size, translation, eulerRadians, extentsAscending } = data.thinPanel;
    const rotation = new Euler(eulerRadians[0], eulerRadians[1], eulerRadians[2]);
    const vertices = Array.from({ length: 8 }, (_, i) =>
      new Vector3(i & 1 ? size[0] : 0, i & 2 ? size[1] : 0, i & 4 ? size[2] : 0)
        .applyEuler(rotation).add(new Vector3(translation[0], translation[1], translation[2])).toArray() as [number, number, number],
    );
    const result = polyhedronExtents(vertices, [0, 2, 3]);
    result.forEach((v, i) => expect(v).toBeCloseTo(extentsAscending[i], 11));
  });
  it("preserves the signed volume of an inward dimple", () => {
    const { vertices, triangles, signedVolume: expected } = data.concave;
    expect(polyhedronFault(vertices, triangles)).toBeNull();
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(vertices.flat(), 3));
    geometry.setIndex(triangles.flat());
    expect(signedVolume(geometry)).toBeCloseTo(expected, 7);
    expect(meshIntegrity(vertices.flat(), triangles.flat()).signedVolume).toBeCloseTo(expected, 10);
  });
  it("takes several shells, apart or overlapping, and refuses one of them wound inward", () => {
    const shifted = data.vertices.map(([x, y, z]: number[]) => [x! + 10, y!, z!]);
    const second = data.triangles.map((t: number[]) => t.map((v) => v + data.vertices.length));
    const vertices = [...data.vertices, ...shifted] as [number, number, number][];
    expect(polyhedronFault(vertices, [...data.triangles, ...second])).toBeNull();
    const geometry = new BufferGeometry();
    geometry.setAttribute("position", new Float32BufferAttribute(vertices.flat(), 3));
    geometry.setIndex([...data.triangles, ...second].flat());
    expect(signedVolume(geometry)).toBeCloseTo(2 * data.signedVolume, 6);
    const overlapping = data.vertices.map(([x, y, z]: number[]) => [x! + 1e-3, y!, z!]);
    expect(polyhedronFault([...data.vertices, ...overlapping], [...data.triangles, ...second])).toBeNull();
    expect(polyhedronFault(vertices, [...data.triangles, ...second.map(([a, b, c]: number[]) => [a, c, b])])).toBe("triangles");
  });
  it("only warns of a shell that passes through itself, so the plant it belongs to is still shown", () => {
    const crossed = data.invalid.find((c: { name: string }) => c.name === "crossed bipolar shell with positive signed volume");
    const document = JSON.parse(readFileSync(new URL("../../🧫️fixtures/🧵️loft/🔣️.json", import.meta.url), "utf8")).cases[0].document as ModelDocument;
    const issues = validateModel({ ...document, solids: [{ ...solid, node: document.nodes[0]!.id, material: document.materials[0]!.id, vertices: crossed.vertices ?? data.vertices, triangles: crossed.triangles }] });
    expect(issues.map((issue) => [issue.severity, issue.code])).toEqual([["warning", "self-intersection"]]);
  });
  for (const c of data.invalid) it(c.name, () => expect(polyhedronFault(c.vertices ?? data.vertices, c.triangles)).not.toBeNull());
});
