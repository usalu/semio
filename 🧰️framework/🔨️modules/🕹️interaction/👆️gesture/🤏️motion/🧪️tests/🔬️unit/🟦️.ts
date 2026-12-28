/** 🧪️ Two-finger motions against the shared cases; matrices are composed a second time with gl-matrix `mat2d`, and view matrices inverted with mathjs `inv`. */
import { mat2d } from "gl-matrix";
import { inv, multiply } from "mathjs";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { pinchDocumentMatrix, pinchMotion, pinchStart, pinchViewMove, ROTATION_DEAD_ZONE, type PinchMatrix, type PinchMotion, type PinchPoint } from "../../🟦️";

type Pair = [PinchPoint, PinchPoint];
const radians = (degrees: number) => (degrees * Math.PI) / 180;
const near = (actual: readonly number[], expected: readonly number[], name: string) => actual.forEach((value, at) => expect(value, name).toBeCloseTo(expected[at]!, 9));
const rows = ([a, b, c, d, e, f]: PinchMatrix) => [[a, c, e], [b, d, f], [0, 0, 1]];
const columns = (matrix: number[][]): number[] => [matrix[0]![0]!, matrix[1]![0]!, matrix[0]![1]!, matrix[1]![1]!, matrix[0]![2]!, matrix[1]![2]!];

describe("two-finger motion", () => {
  it("answers the shared motions", () => {
    for (const row of fixture.motions) {
      const from = row.from as Pair, to = row.to as Pair;
      const motion = pinchMotion(from, to, { ...pinchStart(from), scale: row.lastScale, turn: row.lastTurn }, row.deadZone);
      near(motion.midpoint, row.midpoint, row.name);
      near([motion.scale, motion.turn, motion.rotation], [row.scale, row.turn, row.rotation], row.name);
      near(motion.matrix, row.matrix, row.name);
      const [x, y] = pinchStart(from).midpoint;
      const oracle = mat2d.fromTranslation(mat2d.create(), [motion.midpoint[0], motion.midpoint[1]]);
      mat2d.rotate(oracle, oracle, motion.rotation);
      mat2d.scale(oracle, oracle, [motion.scale, motion.scale]);
      mat2d.translate(oracle, oracle, [-x, -y]);
      motion.matrix.forEach((value, at) => expect(value, row.name).toBeCloseTo(oracle[at]!, 4));
    }
  });
  it("adds turns up over several samples", () => {
    for (const row of fixture.sequences) {
      const from: Pair = [[0, 0], [10, 0]];
      let motion: PinchMotion = pinchStart(from);
      row.angles.forEach((angle, at) => {
        const [x, y] = [5 * Math.cos(radians(angle)), 5 * Math.sin(radians(angle))];
        motion = pinchMotion(from, [[5 - x, -y], [5 + x, y]], motion, radians(row.deadZone));
        near([motion.turn, motion.rotation], [radians(row.turns[at]!), radians(row.rotations[at]!)], row.name);
      });
    }
  });
  it("hands the view steps that multiply to the motion", () => {
    for (const row of fixture.moves) {
      const from = row.from as Pair;
      let motion = pinchStart(from), total = rows([1, 0, 0, 1, 0, 0]);
      row.samples.forEach((sample, at) => {
        const next = pinchMotion(from, sample as Pair, motion, row.deadZone);
        const step = pinchViewMove(motion, next), expected = row.steps[at]!;
        near(step.matrix, expected.matrix, row.name);
        near(step.from, expected.from, row.name);
        near(step.to, expected.to, row.name);
        const [a, b, c, d, e, f] = step.matrix;
        near([a * step.from[0] + c * step.from[1] + e, b * step.from[0] + d * step.from[1] + f], step.to, row.name);
        total = multiply(rows(step.matrix), total) as number[][];
        motion = next;
      });
      near(columns(total), row.total, row.name);
      near(motion.matrix, row.total, row.name);
    }
  });
  it("answers both targets under a turned and zoomed view", () => {
    for (const row of fixture.targets) {
      const view = row.view as unknown as PinchMatrix, from = row.from as Pair;
      const motion = pinchMotion(from, row.to as Pair, pinchStart(from), 0);
      near(pinchDocumentMatrix(view, motion.matrix)!, row.document, row.name);
      near(columns(multiply(inv(rows(view)), multiply(rows(motion.matrix), rows(view))) as number[][]), row.document, row.name);
      near(pinchViewMove(pinchStart(from), motion).matrix, row.step, row.name);
      near(columns(multiply(rows(motion.matrix), rows(view)) as number[][]), row.nextView, row.name);
    }
  });
  it("keeps the last motion for what is not a number and never turns singular", () => {
    const from: Pair = [[0, 0], [10, 0]];
    const last = pinchMotion(from, [[0, 0], [20, 0]], pinchStart(from), ROTATION_DEAD_ZONE);
    expect(pinchMotion(from, [[0, 0], [NaN, 2]], last, 0)).toBe(last);
    expect(pinchMotion(from, [[4, 4], [4, 4]], last, ROTATION_DEAD_ZONE).scale).toBe(2);
    expect(pinchDocumentMatrix([0, 0, 0, 0, 0, 0], last.matrix)).toBeNull();
  });
});
