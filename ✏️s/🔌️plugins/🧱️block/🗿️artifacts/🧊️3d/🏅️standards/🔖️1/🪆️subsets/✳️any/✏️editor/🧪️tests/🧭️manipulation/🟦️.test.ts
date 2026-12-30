/** 🧭️ Independent oracle of the block manipulation fixture: Three.js turns, frames and reads what each command leaves behind. */
import { describe, expect, it } from "bun:test";
import { Quaternion, Vector3 } from "three";
import fixture from "../🧫️fixtures/🧭️manipulation.json";

type Row = { id: string; position: number[]; direction: number[]; radius: number };
const vector = (values: readonly number[]) => new Vector3(values[0], values[1], values[2]);
const close = (actual: readonly number[], expected: readonly number[]) => expected.forEach((value, at) => expect(actual[at]).toBeCloseTo(value, 9));
const picked = (ids: readonly string[]) => fixture.vortices.filter((vortex) => ids.includes(`vortex:${vortex.id}`));
const centre = (rows: readonly Row[]) => rows.reduce((sum, row) => sum.add(vector(row.position)), new Vector3()).divideScalar(rows.length);

describe("turning and dropping", () => {
  for (const row of fixture.edits) it(row.name, () => {
    const rows = fixture.vortices.map((vortex) => ({ ...vortex }));
    const names = new Set(picked(row.ids).map((vortex) => vortex.id));
    for (const vortex of rows.filter((candidate) => names.has(candidate.id))) {
      if (row.operation === "drop") {
        vortex.position = row.position!;
        if (vector(row.normal!).length() > 0) vortex.direction = vector(row.normal!).normalize().toArray();
      } else if (vector(row.axis!).length() > 0) {
        const turn = new Quaternion().setFromAxisAngle(vector(row.axis!).normalize(), row.angle!);
        const pivot = centre(picked(row.ids));
        vortex.position = vector(vortex.position).sub(pivot).applyQuaternion(turn).add(pivot).toArray();
        vortex.direction = vector(vortex.direction).applyQuaternion(turn).toArray();
      }
    }
    rows.forEach((vortex, index) => close([...vortex.position, ...vortex.direction, vortex.radius], [...row.expected[index]!.position, ...row.expected[index]!.direction, row.expected[index]!.radius]));
  });
});

describe("camera", () => {
  const { position, target } = fixture.camera;
  for (const row of fixture.focus) it(row.name, () => {
    const rows = picked(row.ids);
    if (!rows.length) return expect(row.expected).toBeNull();
    const middle = centre(rows);
    const extent = Math.max(...rows.map((vortex) => vector(vortex.position).distanceTo(middle) + vortex.radius));
    close(vector(position).sub(vector(target)).normalize().multiplyScalar(extent * 3 + 0.5).add(middle).toArray(), row.expected!.position);
    close(middle.toArray(), row.expected!.target);
  });
  for (const row of fixture.views) it(`the ${row.view} view keeps the distance`, () => {
    close(vector(row.direction).normalize().multiplyScalar(vector(position).distanceTo(vector(target))).add(vector(target)).toArray(), row.expected);
  });
});

describe("handles", () => {
  for (const row of fixture.gumball) it(row.name, () => {
    const rows = row.utility === "select" ? picked(row.selected) : [];
    if (!rows.length) return expect(row.target).toBeNull();
    close(centre(rows).toArray(), row.target!);
  });
});

describe("metadata lines", () => {
  const author = /^([^<]+?)\s*(?:<\s*([^<>]*?)\s*>)?$/;
  const patterns: Record<string, RegExp> = { author, attribute: /^\s*[^=\s][^=]*=.*$/, rule: /^[^<>]+(<>|>)\s*[^<>\s][^<>]*$/ };
  for (const row of fixture.metadataCases) it(row.name, () => {
    const value = row.value.trim();
    const pattern = patterns[row.field];
    expect(Boolean(pattern && value && !pattern.test(value))).toBe(row.refused);
  });
});

describe("camera fallback", () => {
  it("an empty block's pose is the isometric offset from its target", async () => {
    const surface = (await import("../🧫️fixtures/🖱️editor-surface.json")).default;
    close(vector(surface.cameraFallback.target).add(new Vector3(4, -4, 3)).toArray(), surface.cameraFallback.position);
  });
});
