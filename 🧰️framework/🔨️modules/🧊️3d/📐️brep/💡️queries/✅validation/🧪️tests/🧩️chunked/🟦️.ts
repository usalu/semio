import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Box3, BoxGeometry, Vector3 } from "three";

const fixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🧩️chunked/🔣️.json"), "utf8"));

const sides = () => {
  const geometry = new BoxGeometry(1, 1, 1);
  const position = geometry.getAttribute("position");
  const index = geometry.getIndex()!;
  return geometry.groups.map((group) => Array.from({ length: group.count }, (_, i) => new Vector3().fromBufferAttribute(position, index.getX(group.start + i))));
};

const uses = (faces: { points: Vector3[]; flipped: boolean }[]) => {
  const table = new Map<string, number[]>();
  for (const { points, flipped } of faces) {
    const boundary = new Map<string, [string, string]>();
    for (let i = 0; i < points.length; i += 3) {
      for (let j = 0; j < 3; j++) {
        const a = points[i + j].toArray().join(), b = points[i + ((j + 1) % 3)].toArray().join();
        if (boundary.has(`${b}|${a}`)) boundary.delete(`${b}|${a}`);
        else boundary.set(`${a}|${b}`, [a, b]);
      }
    }
    for (const [a, b] of boundary.values()) {
      const key = [a, b].sort().join("|");
      table.set(key, [...(table.get(key) ?? []), (a < b) !== flipped ? 1 : -1]);
    }
  }
  return [...table.values()];
};

test("chunked validation defects agree with independent box topology", () => {
  const box = sides().map((points) => ({ points, flipped: false }));
  expect(box.length).toBe(fixture.boxFaces);
  expect(uses(box).every((use) => use.length === 2 && use[0] !== use[1])).toBe(true);
  expect(uses(box.slice(0, -1)).filter((use) => use.length !== 2).length).toBe(fixture.expected.shellNotClosed);
  const flipped = box.map((face, i) => ({ ...face, flipped: i === 0 }));
  expect(uses(flipped).filter((use) => use.length === 2 && use[0] === use[1]).length).toBe(fixture.expected.orientationInconsistent);
  const bounds = box.map((face) => new Box3().setFromPoints(face.points));
  expect(bounds.flatMap((a) => bounds.filter((b) => a.equals(b))).length).toBe(fixture.expected.coincidentFacePairs);
});

test("chunked validation unit extents follow the fixture's body", () => {
  const counts: Record<string, number> = {};
  for (let solid = 0; solid < fixture.boxes; solid++) {
    const faces = fixture.boxFaces - (solid === fixture.openSolid ? 1 : 0);
    counts[faces] = (counts[faces] ?? 0) + 1;
  }
  counts[2 * fixture.boxFaces] = 1;
  expect(counts).toEqual(fixture.expected.solidFaceCounts);
  expect(fixture.boxes + 1).toBe(fixture.expected.shells);
  expect(fixture.boxes * fixture.boxFaces).toBe(fixture.expected.faces);
});
