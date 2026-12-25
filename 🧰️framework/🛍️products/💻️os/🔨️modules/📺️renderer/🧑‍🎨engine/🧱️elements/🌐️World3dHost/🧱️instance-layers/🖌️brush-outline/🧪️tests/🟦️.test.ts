import { expect, test } from "bun:test";
import { Box3, BufferAttribute, BufferGeometry, Mesh, Raycaster, Vector3 } from "three";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { BRUSH_OUTLINE_POINTS, writeBrushOutline } from "../🟦️.ts";

type Parameters3 = Parameters<typeof writeBrushOutline>;

test("the outline is the brush of texture space laid on the face", () => {
  for (const row of fixture) {
    const target = new Float32Array(BRUSH_OUTLINE_POINTS * 3);
    const drawn = writeBrushOutline(target, row, row.at as unknown as Parameters3[2], row.points as unknown as Parameters3[3], row.uvs as unknown as Parameters3[4]);
    expect(drawn, row.name).toBe(row.size !== null);
    if (!row.size) continue;
    const size = new Box3().setFromBufferAttribute(new BufferAttribute(target, 3)).getSize(new Vector3()).toArray();
    size.forEach((side, axis) => expect(Math.abs(side - row.size[axis]!), `${row.name}, axis ${axis}`).toBeLessThan(0.01 * Math.max(1, row.size[axis]!)));
  }
});

test("every outline point lies one brush radius from the hit in the texture three.js reads back", () => {
  const row = fixture[1]!;
  const wide = new BufferGeometry().setAttribute("position", new BufferAttribute(new Float32Array([-9, -9, 2, 11, -9, 2, 1, 11, 2]), 3));
  wide.setAttribute("uv", new BufferAttribute(new Float32Array([-4.5, -9, 5.5, -9, 0.5, 11]), 2));
  const mesh = new Mesh(wide);
  const target = new Float32Array(BRUSH_OUTLINE_POINTS * 3);
  writeBrushOutline(target, row, row.at as unknown as Parameters3[2], row.points as unknown as Parameters3[3], row.uvs as unknown as Parameters3[4]);
  for (let index = 0; index < BRUSH_OUTLINE_POINTS; index += 1) {
    const hit = new Raycaster(new Vector3(target[index * 3], target[index * 3 + 1], 5), new Vector3(0, 0, -1)).intersectObject(mesh)[0]!;
    expect(Math.hypot(hit.uv!.x - 0.5, hit.uv!.y - 0.5)).toBeCloseTo(row.radius, 4);
  }
});
