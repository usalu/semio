/** 🧪️ Solid cutter geometry against Manifold's independent volume and area. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import { BoxGeometry, CylinderGeometry, Vector3 } from "three";
import { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";
import { solidFaces, SolidSubtraction, subtractSolid, type CutTriangle, type CutPoint } from "../🟦️.ts";
import vectors from "./🔣️.json";

function trianglePoints(point: (corner: number) => CutPoint): [CutPoint, CutPoint, CutPoint] {
  return [point(0), point(1), point(2)];
}

function box(bounds: number[][], source: string, rotation = 0): CutTriangle<string>[] {
  const size = bounds[1]!.map((high, axis) => high - bounds[0]![axis]!) as [number, number, number];
  const centre = bounds[0]!.map((low, axis) => low + size[axis]! / 2) as [number, number, number];
  const geometry = new BoxGeometry(...size).translate(...centre);
  const axis = new Vector3(0, 0, 1);
  try {
    const positions = geometry.getAttribute("position"), indices = geometry.getIndex()!;
    return Array.from({ length: indices.count / 3 }, (_, face) => ({
      source,
      points: trianglePoints((corner) => new Vector3().fromBufferAttribute(positions, indices.getX(face * 3 + corner)).applyAxisAngle(axis, rotation * Math.PI / 180).toArray()),
    }));
  } finally { geometry.dispose(); }
}

for (const example of vectors.cases) test(example.id, async () => {
  const wasm = await loadManifold();
  wasm.setup();
  const allocations: InstanceType<typeof wasm.Manifold>[] = [];
  function reference(bounds: number[][]) {
    const size = bounds[1]!.map((high, axis) => high - bounds[0]![axis]!) as [number, number, number];
    const stock = wasm.Manifold.cube(size);
    const placed = stock.translate(bounds[0] as [number, number, number]);
    allocations.push(stock, placed);
    return placed;
  }
  const slices = new Slices();
  const operation = new SolidSubtraction(await slices.drain(solidFaces(box(example.stock, "stock"))));
  let expected = reference(example.stock);
  try {
    for (const [index, bounds] of example.tools.entries()) {
      const rotation = example.toolRotationZ ?? 0;
      const cutter = await slices.drain(solidFaces(box(bounds, `tool-${index}`, rotation)));
      await slices.drain(operation.apply(cutter));
      const placed = reference(bounds);
      const rotated = rotation ? placed.rotate([0, 0, rotation]) : placed;
      if (rotated !== placed) allocations.push(rotated);
      expected = expected.subtract(rotated);
      allocations.push(expected);
    }
    let area = 0, volume = 0;
    for (const face of operation.faces) {
      expect(face.flipped).toBe(face.source !== "stock");
      const points = face.vertices.map(({ point, weights }) => {
        expect(weights[0] + weights[1] + weights[2]).toBeCloseTo(1, 8);
        return new Vector3(...point);
      });
      const a = points[0]!;
      for (let index = 1; index + 1 < points.length; index++) {
        const b = points[index]!, c = points[index + 1]!;
        area += b.clone().sub(a).cross(c.clone().sub(a)).length() / 2;
        volume += a.dot(b.clone().cross(c)) / 6;
      }
    }
    expect(volume).toBeCloseTo(expected.volume(), 7);
    expect(area).toBeCloseTo(expected.surfaceArea(), 7);
    expect(volume).toBeCloseTo(example.volume, 7);
    expect(area).toBeCloseTo(example.area, 7);
  } finally { for (const allocation of allocations.reverse()) allocation.delete(); }
});

test("refuses an open boundary and cancels while preparing a solid", async () => {
  expect(() => [...solidFaces(box(vectors.cases[0]!.stock, "stock").slice(1))]).toThrow("closed");
  const controller = new AbortController();
  controller.abort(new Error("cancelled cutter"));
  expect(() => new Slices(controller.signal)).toThrow("cancelled cutter");
});


test("numerical UV seams close before subtraction, while real gaps are refused", async () => {
  const { radius, height, segments, cutBounds, acceptedGap, rejectedGap } = vectors.cylinderSeam;
  const cylinder = new CylinderGeometry(radius, radius, height, segments);
  const wasm = await loadManifold();
  wasm.setup();
  const reference = wasm.Manifold.cylinder(height, radius, radius, segments, true);
  const tool = wasm.Manifold.cube([1, 1, 1], true);
  const expected = reference.subtract(tool);
  try {
    const positions = cylinder.getAttribute("position"), indices = cylinder.getIndex()!;
    function triangles(gap: number): CutTriangle<string>[] {
      return Array.from({ length: indices.count / 3 }, (_, face) => ({
        source: "stock",
        points: trianglePoints((corner) => {
          const point = new Vector3().fromBufferAttribute(positions, indices.getX(face * 3 + corner));
          if (point.x < 0 && point.x > -1e-14 && point.z === radius) point.x -= gap;
          return point.toArray();
        }),
      }));
    }
    const slices = new Slices();
    const actual = await slices.drain(subtractSolid(
      await slices.drain(solidFaces(triangles(acceptedGap))),
      await slices.drain(solidFaces(box(cutBounds, "tool"))),
    ));
    let volume = 0;
    for (const { vertices } of actual) {
      const a = new Vector3(...vertices[0]!.point);
      for (let index = 1; index + 1 < vertices.length; index++) {
        volume += a.dot(new Vector3(...vertices[index]!.point).cross(new Vector3(...vertices[index + 1]!.point))) / 6;
      }
    }
    expect(volume).toBeCloseTo(expected.volume(), 5);
    await expect(slices.drain(solidFaces(triangles(rejectedGap)))).rejects.toThrow("closed boundary");
  } finally {
    expected.delete(); tool.delete(); reference.delete(); cylinder.dispose();
  }
});


test("ordered through-cutters stay within the Boolean budget on a dense convex source", async () => {
  const { radius, height, segments, cuts } = vectors.denseCylinder;
  const cylinder = new CylinderGeometry(radius, radius, height, segments);
  const positions = cylinder.getAttribute("position"), indices = cylinder.getIndex()!;
  const triangles = Array.from({ length: indices.count / 3 }, (_, face): CutTriangle<string> => ({
    source: "stock",
    points: trianglePoints((corner) => new Vector3().fromBufferAttribute(positions, indices.getX(face * 3 + corner)).toArray()),
  }));
  cylinder.dispose();
  const wasm = await loadManifold();
  wasm.setup();
  const disk = wasm.CrossSection.circle(radius, segments);
  const opening = wasm.CrossSection.square([0.6, 1], true);
  const leftHole = opening.translate([-0.75, 0]), rightHole = opening.translate([0.75, 0]);
  const leftProfile = disk.subtract(leftHole);
  const profile = leftProfile.subtract(rightHole);
  const expected = profile.extrude(height);
  try {
    const slices = new Slices();
    const operation = new SolidSubtraction(await slices.drain(solidFaces(triangles)));
    for (const [index, bounds] of cuts.entries()) {
      await slices.drain(operation.apply(await slices.drain(solidFaces(box(bounds, `tool-${index}`)))));
    }
    let volume = 0, area = 0;
    for (const { vertices } of operation.faces) {
      const a = new Vector3(...vertices[0]!.point);
      for (let index = 1; index + 1 < vertices.length; index++) {
        const b = new Vector3(...vertices[index]!.point), c = new Vector3(...vertices[index + 1]!.point);
        volume += a.dot(b.clone().cross(c)) / 6;
        area += b.sub(a).cross(c.sub(a)).length() / 2;
      }
    }
    expect(volume).toBeCloseTo(expected.volume(), 5);
    expect(area).toBeCloseTo(expected.surfaceArea(), 5);
  } finally {
    for (const part of [expected, profile, leftProfile, rightHole, leftHole, opening, disk]) part.delete();
  }
});
