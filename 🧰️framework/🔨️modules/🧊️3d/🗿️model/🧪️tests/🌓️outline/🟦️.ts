/** 🌓️ The outline a triangle mesh casts on a plane: `meshTopology` and `projectedOutline` against the hand-computed areas and boxes of the fixture and against shapely, which unites the projected triangles one by one (🐍️.py, the locked uv oracle group); the rings the kernel casts are united for the comparison by shapely too, so no union of the kernel's own judges it.
 * @see ../../🌓️outline/🟦️.ts
 * @see ../../🧫️fixtures/🌓️outline/🔣️.json — the vectors */
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { crossesItself, meshTopology, projectedOutline, tessellateSolid } from "../../🟦️.ts";
import { fixture } from "../🧰️support/🟦️.ts";
import { pythonOracle } from "../🧰️support/🐍️oracle/🟦️.ts";

type Case = { name: string; mesh: { positions: number[]; indices: number[] }; map: number[]; area: number; box: number[] | null; rings: number | null };
type Found = { area: number; box: number[] | null };
type Judged = Found & { rings: Found };

const data = fixture<{ areaTolerance: number; boxTolerance: number; cases: Case[]; crossing: { name: string; ring: number[]; crosses: boolean }[] }>("🌓️outline");
const ORACLE = fileURLToPath(new URL("./🐍️.py", import.meta.url));

const signedArea = (ring: ArrayLike<number>): number => {
  let twice = 0;
  for (let i = 0, n = ring.length / 2; i < n; i++) twice += ring[2 * i]! * ring[2 * ((i + 1) % n) + 1]! - ring[2 * ((i + 1) % n)]! * ring[2 * i + 1]!;
  return twice / 2;
};

const outlineOf = (c: Pick<Case, "mesh" | "map">): Float64Array[] => projectedOutline(meshTopology(c.mesh.positions, c.mesh.indices), c.mesh.positions, c.map);

const expectFound = (label: string, found: Found, expected: Found, areaTolerance: number, boxTolerance: number): void => {
  expect(Math.abs(found.area - expected.area), `${label} area`).toBeLessThanOrEqual(areaTolerance);
  expect(found.box === null, `${label} empty`).toBe(expected.box === null);
  if (found.box !== null && expected.box !== null) for (let k = 0; k < 4; k++) expect(Math.abs(found.box[k]! - expected.box[k]!), `${label} box ${k}`).toBeLessThanOrEqual(boxTolerance);
};

describe("🌓️ projectedOutline", () => {
  const oracle = pythonOracle<Record<string, Judged>>(ORACLE, { cases: data.cases.map((c) => ({ ...c, rings: outlineOf(c).map((ring) => [...ring]) })) });

  for (const c of data.cases) {
    it(`${c.name}: the rings unite to the hand-computed area and box, and to what shapely unites from the triangles`, () => {
      const rings = outlineOf(c);
      const found = oracle[c.name]!.rings;
      expectFound("hand-computed", found, { area: c.area, box: c.box }, data.areaTolerance, data.boxTolerance);
      expectFound("shapely", found, oracle[c.name]!, data.areaTolerance, data.boxTolerance);
      if (c.rings !== null) expect(rings.length).toBe(c.rings);
    });

    it(`${c.name}: every ring is a simple counter-clockwise polygon`, () => {
      for (const ring of outlineOf(c)) {
        expect(ring.length).toBeGreaterThanOrEqual(6);
        expect(signedArea(ring)).toBeGreaterThan(0);
        expect(crossesItself(ring)).toBe(false);
      }
    });
  }

  it("casts far fewer rings than triangles from the kernel's own solids, in directions that are no axis of theirs, and shapely unites the same area from the triangles", () => {
    const solids = [
      { id: "ellipsoid", node: "root", material: "m", kind: "ellipsoid", radii: [0.3, 0.2, 0.1] },
      { id: "capsule", node: "root", material: "m", kind: "capsule", p0: [0, 0, 0], p1: [0, 0.5, 0.1], r0: 0.1, r1: 0.04 },
      { id: "ring", node: "root", material: "m", kind: "revolve", profile: [[0, 0.3], [0.05, 0.35], [0, 0.4], [-0.05, 0.35], [0, 0.3]], axis: [0, 1, 0], origin: [0, 0, 0] },
    ];
    const maps = [[0.8, 0.36, 0.48, 0, -0.6, 0.48, 0.64, 0], [0.6, 0, -0.8, 0.1, 0, 1, 0, -0.2]];
    const cases = solids.flatMap((solid) => {
      const mesh = tessellateSolid(solid as never, { chordM: 0.002, minSegments: 16, maxSegments: 48 });
      return maps.map((map, k) => ({ name: `${solid.id} ${k}`, mesh: { positions: [...mesh.positions], indices: [...mesh.indices] }, map }));
    });
    const expected = pythonOracle<Record<string, Judged>>(ORACLE, { cases: cases.map((c) => ({ ...c, rings: outlineOf(c).map((ring) => [...ring]) })) });
    for (const c of cases) {
      const rings = outlineOf(c);
      expectFound(c.name, expected[c.name]!.rings, expected[c.name]!, 1e-9, 1e-9);
      expect(rings.length, `${c.name} rings of ${c.mesh.indices.length / 3} triangles`).toBeLessThanOrEqual(c.mesh.indices.length / 3 / 20);
      for (const ring of rings) expect(crossesItself(ring)).toBe(false);
    }
  });

  it("welds vertices by position: a cube whose faces repeat their corners is closed and casts one ring", () => {
    const c = data.cases[0]!;
    const positions: number[] = [];
    const indices: number[] = [];
    c.mesh.indices.forEach((vertex, i) => {
      positions.push(...c.mesh.positions.slice(3 * vertex, 3 * vertex + 3));
      indices.push(i);
    });
    const topology = meshTopology(positions, indices);
    expect([topology.closed, topology.vertex.length, topology.triangles]).toEqual([true, 8, 12]);
    expect([...topology.neighbours].every((neighbour) => neighbour >= 0)).toBe(true);
    expect(projectedOutline(topology, positions, c.map).length).toBe(1);
  });
});

describe("🌓️ crossesItself", () => {
  for (const c of data.crossing) it(c.name, () => expect(crossesItself(c.ring)).toBe(c.crosses));
});
