import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { BoxGeometry, type BufferGeometry, ConeGeometry, CylinderGeometry, SphereGeometry, TorusGeometry, Vector3 } from "three";
import { ConvexHull } from "three/examples/jsm/math/ConvexHull.js";
import { disagreements, type FixtureCase, type OracleResult } from "../../../🧪️tests/🧰️oracle-support/🟦️.ts";

type Fixture = { tolerance: number; cases: FixtureCase[] };
const fixture = JSON.parse(readFileSync(new URL("../../../../../../🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/🧊️brep-primitive/🔣️.json", import.meta.url), "utf8")) as Fixture;
const catalogue = JSON.parse(readFileSync(new URL("../../../../../🗂️catalogue/🔣️brep-primitive.json", import.meta.url), "utf8")) as { kinds: { id: string }[] };
const prefix = "generation3d.geometry.";

/** 📐️ Signed enclosed volume and surface area of an outward-wound triangle mesh, summed per triangle with three's Vector3. */
const measure = (geometry: BufferGeometry): { volume: number; area: number } => {
  const position = geometry.getAttribute("position");
  const index = geometry.getIndex();
  const count = index ? index.count : position.count;
  const corner = (at: number): Vector3 => new Vector3().fromBufferAttribute(position, index ? index.getX(at) : at);
  let volume = 0;
  let area = 0;
  for (let at = 0; at < count; at += 3) {
    const [a, b, c] = [corner(at), corner(at + 1), corner(at + 2)];
    volume += a.dot(new Vector3().crossVectors(b, c)) / 6;
    area += new Vector3().crossVectors(new Vector3().subVectors(b, a), new Vector3().subVectors(c, a)).length() / 2;
  }
  return { volume, area };
};

const solid = (volume: number, area: number): OracleResult => ({ outputs: { shape: { kind: "solid", volume, area } } });

/** 🧊️ Recomputes one case: the box with three's BoxGeometry, the sphere from its closed forms. */
const oracle = ({ kind, inputs }: FixtureCase): OracleResult => {
  switch (kind) {
    case "brep.primitive.box": {
      const [width, depth, height] = [inputs.width, inputs.depth, inputs.height] as number[];
      if (!(width > 0 && depth > 0 && height > 0)) return { fault: { code: `${prefix}kernel` } };
      const { volume, area } = measure(new BoxGeometry(width, height, depth));
      return solid(volume, area);
    }
    case "brep.primitive.sphere": {
      const radius = inputs.radius as number;
      return radius > 0 ? solid((4 / 3) * Math.PI * radius ** 3, 4 * Math.PI * radius ** 2) : { fault: { code: `${prefix}kernel` } };
    }
    case "brep.primitive.cylinder": {
      const [radius, height] = [inputs.radius, inputs.height] as number[];
      return radius > 0 && height > 0 ? solid(Math.PI * radius ** 2 * height, 2 * Math.PI * radius * (radius + height)) : { fault: { code: `${prefix}kernel` } };
    }
    case "brep.primitive.cone": {
      const [radius, height] = [inputs.radius, inputs.height] as number[];
      return radius > 0 && height > 0 ? solid((Math.PI * radius ** 2 * height) / 3, Math.PI * radius * (radius + Math.hypot(radius, height))) : { fault: { code: `${prefix}kernel` } };
    }
    case "brep.primitive.torus": {
      const [major, minor] = [inputs.major, inputs.minor] as number[];
      return major > 0 && minor > 0 && minor < major ? solid(2 * Math.PI ** 2 * major * minor ** 2, 4 * Math.PI ** 2 * major * minor) : { fault: { code: `${prefix}kernel` } };
    }
    case "brep.primitive.convexHull": {
      const hull = new ConvexHull().setFromPoints((inputs.points as number[][]).map(([x, y, z]) => new Vector3(x, y, z)));
      const facets = hull.faces.flatMap((face) => { const out: Vector3[][] = []; let edge = face.edge; const corners: Vector3[] = []; do { corners.push(edge.head().point); edge = edge.next; } while (edge !== face.edge); for (let at = 1; at + 1 < corners.length; at += 1) out.push([corners[0], corners[at], corners[at + 1]]); return out; });
      const volume = facets.reduce((sum, [a, b, c]) => sum + a.dot(new Vector3().crossVectors(b, c)) / 6, 0);
      const area = facets.reduce((sum, [a, b, c]) => sum + new Vector3().crossVectors(new Vector3().subVectors(b, a), new Vector3().subVectors(c, a)).length() / 2, 0);
      return Math.abs(volume) > 1e-9 ? solid(Math.abs(volume), area) : { fault: { code: `${prefix}kernel` } };
    }
    default: throw new Error(`no oracle for ${kind}`);
  }
};

test("the fixture states the seed kinds, all of them catalogue kinds of brep.primitive", () => {
  const kinds = new Set(catalogue.kinds.map(({ id }) => id));
  expect([...new Set(fixture.cases.map(({ kind }) => kind))].sort()).toEqual(catalogue.kinds.map(({ id }) => id).sort());
  for (const { kind } of fixture.cases) expect(kinds.has(kind)).toBe(true);
});

test("three and the closed forms recompute the volume and area of every case", () => {
  expect(disagreements(fixture.cases, oracle, fixture.tolerance)).toEqual([]);
});

test("a faceted three SphereGeometry converges on the closed forms the kernel's exact sphere states", () => {
  for (const radius of [1, 1.5]) {
    const { volume, area } = measure(new SphereGeometry(radius, 256, 128));
    expect(Math.abs(volume / ((4 / 3) * Math.PI * radius ** 3) - 1)).toBeLessThan(5e-4);
    expect(Math.abs(area / (4 * Math.PI * radius ** 2) - 1)).toBeLessThan(5e-4);
  }
});

test("faceted three cylinder, cone and torus geometries converge on the closed forms the kernel's exact solids state", () => {
  const near = (found: number, exact: number): void => expect(Math.abs(found / exact - 1)).toBeLessThan(5e-3);
  const cylinder = measure(new CylinderGeometry(1, 1, 2, 256));
  near(Math.abs(cylinder.volume), 2 * Math.PI); near(cylinder.area, 6 * Math.PI);
  const cone = measure(new ConeGeometry(1, 3, 256));
  near(Math.abs(cone.volume), Math.PI); near(cone.area, Math.PI * (1 + Math.sqrt(10)));
  const torus = measure(new TorusGeometry(2, 0.5, 128, 256));
  near(Math.abs(torus.volume), Math.PI ** 2); near(torus.area, 4 * Math.PI ** 2);
});
