import { expect, test } from "bun:test";
import { BoxGeometry, CircleGeometry, ConeGeometry, CylinderGeometry, Matrix4, Plane, SphereGeometry, TorusGeometry, Vector3, type BufferGeometry } from "three";
import fixture from "../🧫️fixtures/🧭️modelling/🔣️.json";

const expected = (name: string, channel: string, kind: "volume" | "area" | "length" | "centroid" | "number") => {
  const row = fixture.cases.find((row) => row.name === name)!.expect!.find((row) => row.channel === channel && kind in row)! as Record<string, unknown>;
  return row[kind] as number & number[];
};

const solid = (geometry: BufferGeometry) => {
  const source = geometry.index ? geometry.toNonIndexed() : geometry;
  const position = source.getAttribute("position");
  const [a, b, c, centroid, moment] = [new Vector3(), new Vector3(), new Vector3(), new Vector3(), new Vector3()];
  let volume = 0;
  let area = 0;
  for (let index = 0; index < position.count; index += 3) {
    a.fromBufferAttribute(position, index);
    b.fromBufferAttribute(position, index + 1);
    c.fromBufferAttribute(position, index + 2);
    const tetrahedron = a.dot(moment.copy(b).cross(c)) / 6;
    volume += tetrahedron;
    centroid.addScaledVector(moment.copy(a).add(b).add(c), tetrahedron / 4);
    area += moment.copy(b).sub(a).cross(c.clone().sub(a)).length() / 2;
  }
  return { volume: Math.abs(volume), area, centroid: centroid.divideScalar(volume) };
};

const within = (actual: number, wanted: number, relative: number) => expect(Math.abs(actual - wanted)).toBeLessThanOrEqual(relative * Math.max(1, Math.abs(wanted)));

test("tessellated three.js solids reproduce the expected volumes and areas", () => {
  const cylinder = solid(new CylinderGeometry(1, 1, 1, 2048));
  within(cylinder.volume, expected("cylinder measures", "solid", "volume"), 1e-5);
  within(cylinder.area, expected("cylinder measures", "solid", "area"), 1e-5);
  const sphere = solid(new SphereGeometry(2, 1024, 512));
  within(sphere.volume, expected("sphere measures", "solid", "volume"), 1e-4);
  within(sphere.area, expected("sphere measures", "solid", "area"), 1e-4);
  const cone = solid(new ConeGeometry(3, 4, 2048));
  within(cone.volume, expected("cone measures", "solid", "volume"), 1e-5);
  within(cone.area, expected("cone measures", "solid", "area"), 1e-5);
  within(cone.centroid.y + 2, expected("cone measures", "solid", "centroid")[2]!, 1e-5);
  const torus = solid(new TorusGeometry(2, 0.5, 512, 1024));
  within(torus.volume, expected("torus measures", "solid", "volume"), 1e-4);
  within(torus.area, expected("torus measures", "solid", "area"), 1e-4);
});

test("box unions, differences and intersections agree with exact cell integration", () => {
  const cells = (inside: (first: boolean, second: boolean) => boolean) => {
    const boxes = [0, 1].map((shift) => new BoxGeometry(3, 3, 3).translate(shift + 1.5, 1.5, 1.5));
    for (const box of boxes) box.computeBoundingBox();
    const centre = new Vector3();
    const moment = new Vector3();
    let volume = 0;
    for (let x = 0; x < 4; x++)
      for (let y = 0; y < 3; y++)
        for (let z = 0; z < 3; z++) {
          centre.set(x + 0.5, y + 0.5, z + 0.5);
          if (!inside(boxes[0]!.boundingBox!.containsPoint(centre), boxes[1]!.boundingBox!.containsPoint(centre))) continue;
          volume += 1;
          moment.add(centre);
        }
    return { volume, centroid: moment.divideScalar(volume).toArray() };
  };
  for (const [name, inside] of [
    ["fuse of overlapping cubes", (a: boolean, b: boolean) => a || b],
    ["cut of overlapping cubes", (a: boolean, b: boolean) => a && !b],
    ["intersection of overlapping cubes", (a: boolean, b: boolean) => a && b],
  ] as const) {
    const actual = cells(inside);
    expect(actual.volume).toBe(expected(name, "solid", "volume"));
    expect(actual.centroid).toEqual(expected(name, "solid", "centroid"));
  }
});

test("section areas, lengths and centroids of placed primitives agree with three.js", () => {
  within(solid(new BoxGeometry(2, 3, 4)).area, expected("box measures", "solid", "area"), 1e-6);
  const disc = new CircleGeometry(1, 4096);
  within(solid(disc).area, expected("section curve of a cylinder", "area", "number"), 1e-5);
  const across = new Plane().setFromNormalAndCoplanarPoint(new Vector3(0, 0, 1), new Vector3(0, 0, 2));
  const box = new BoxGeometry(2, 3, 4).translate(1, 1.5, 2);
  box.computeBoundingBox();
  const size = box.boundingBox!.getSize(new Vector3());
  expect(box.boundingBox!.intersectsPlane(across)).toBe(true);
  expect(size.x * size.y).toBe(expected("section curve of a box", "area", "number"));
  expect(2 * (size.x + size.y)).toBe(expected("section curve of a box", "curves", "length"));
  const placed = new BoxGeometry(2, 3, 4).translate(1, 1.5, 2).applyMatrix4(new Matrix4().makeBasis(new Vector3(0, 1, 0), new Vector3(0, 0, 1), new Vector3(1, 0, 0)).setPosition(1, 2, 3));
  expect(solid(placed).centroid.toArray()).toEqual(expected("box on a plane across x", "solid", "centroid"));
});
