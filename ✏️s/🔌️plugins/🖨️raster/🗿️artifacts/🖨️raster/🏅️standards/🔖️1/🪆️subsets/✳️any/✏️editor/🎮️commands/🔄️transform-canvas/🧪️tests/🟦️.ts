/** 🧪️ Checks the shared canvas table with gl-matrix: the placement is the composed affine, the rectangle its image of the old one. */
import { describe, expect, test } from "bun:test";
import { mat2d, vec2 } from "gl-matrix";
import fixture from "./🧫️fixtures/🔣️.json";

const { x, y, width, height } = fixture.canvas;
const [centreX, centreY] = [x + width / 2, y + height / 2];
const linear: Record<string, (out: mat2d) => mat2d> = {
  rotateClockwise: (out) => mat2d.rotate(out, out, Math.PI / 2),
  rotateCounterclockwise: (out) => mat2d.rotate(out, out, -Math.PI / 2),
  rotate180: (out) => mat2d.rotate(out, out, Math.PI),
  flipHorizontal: (out) => mat2d.scale(out, out, [-1, 1]),
  flipVertical: (out) => mat2d.scale(out, out, [1, -1]),
};

describe("🔄️ canvas operations", () => {
  test.each(fixture.cases)("$operation", (row) => {
    const matrix = mat2d.create();
    mat2d.translate(matrix, matrix, [x + row.canvas.width / 2, y + row.canvas.height / 2]);
    linear[row.operation]!(matrix);
    mat2d.translate(matrix, matrix, [-centreX, -centreY]);
    const corners = [[x, y], [x + width, y + height]].map((corner) => vec2.transformMat2d(vec2.create(), corner as [number, number], matrix));
    for (const axis of [0, 1]) expect(Math.min(...corners.map((corner) => corner[axis]!))).toBeCloseTo(axis ? y : x, 4);
    for (const axis of [0, 1]) expect(Math.abs(corners[1]![axis]! - corners[0]![axis]!)).toBeCloseTo(axis ? row.canvas.height : row.canvas.width, 4);
    const placement = mat2d.multiply(mat2d.create(), matrix, mat2d.fromValues(...(fixture.placement as [number, number, number, number, number, number])));
    row.placement.forEach((value, at) => expect(placement[at]!).toBeCloseTo(value, 4));
  });
});
