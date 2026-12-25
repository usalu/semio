/** 📐️ Which edges of a loaded model the world 3D view outlines. Three.js edge scans at a fixed angle are the oracle. */
import { BoxGeometry, BufferGeometry, EdgesGeometry, Float32BufferAttribute, Group, LineSegments, Mesh } from "three";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/📐️glb-outline.json";
import { applyGlbMeshEdgeBorders, glbOutlineCreaseDegreesV1 } from "../../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";

/** 🌊️ A wavy height field over 20 by 20 units with `side` cells each way. */
const field = (side: number): BufferGeometry => {
  const positions: number[] = [], indices: number[] = [];
  for (let row = 0; row <= side; row++) for (let column = 0; column <= side; column++) {
    const x = (column / side) * 20, z = (row / side) * 20;
    positions.push(x, Math.sin(x) * Math.cos(z), z);
  }
  for (let row = 0; row < side; row++) for (let column = 0; column < side; column++) {
    const a = row * (side + 1) + column, b = a + side + 1;
    indices.push(a, b, a + 1, a + 1, b, b + 1);
  }
  return new BufferGeometry().setAttribute("position", new Float32BufferAttribute(positions, 3)).setIndex(indices);
};

describe("outlines of a loaded model", () => {
  it.each(fixture.rule)("$triangles triangles: crease angle $creaseDegrees", ({ triangles, creaseDegrees }) => {
    expect(glbOutlineCreaseDegreesV1(triangles)).toBe(creaseDegrees);
  });

  it.each(fixture.models)("$id", (model) => {
    const root = new Group();
    for (let part = 0; part < model.meshes; part++) root.add(new Mesh(model.shape === "box" ? new BoxGeometry() : field(model.side!)));
    const meshes = [...root.children] as Mesh[];
    applyGlbMeshEdgeBorders(root, "#000000");
    const outlines = meshes.flatMap((mesh) => mesh.children as LineSegments[]);
    expect(outlines.reduce((sum, line) => sum + line.geometry.getAttribute("position").count / 2, 0)).toBe(model.segments);
    const triangles = meshes.reduce((sum, mesh) => sum + mesh.geometry.index!.count / 3, 0);
    const degrees = glbOutlineCreaseDegreesV1(triangles);
    if (degrees !== null) expect(outlines[0]!.geometry.getAttribute("position").array).toEqual(new EdgesGeometry(meshes[0]!.geometry, degrees).getAttribute("position").array);
  });
});
