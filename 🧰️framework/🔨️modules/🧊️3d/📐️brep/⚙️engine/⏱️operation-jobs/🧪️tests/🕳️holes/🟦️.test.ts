import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🕳️holes/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;

const SEGMENTS = 512;
const BEYOND = 8;
const dot = (a: number[], b: number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;

test("manifold cylinders cut from the box reproduce the analytic hole volumes", () => {
  const [width, depth, height] = law.box as [number, number, number];
  for (const row of law.cases) {
    const radius = row.diameter / 2;
    let axis = dot(row.direction, row.direction) === 0 ? [0, 0, -1] : row.direction;
    if (axis[2]! > 0) axis = axis.map((value) => -value);
    const tilt = (Math.atan2(-axis[0]!, -axis[2]!) * 180) / Math.PI;
    const head = row.head && row.head.diameter > row.diameter ? row.head : null;
    const blind = row.depth > 0;
    const end = blind ? row.depth : BEYOND;
    const piece = (from: number, to: number, first: number, last: number) => Manifold.cylinder(to - from, last, first, SEGMENTS).translate(0, 0, -to);
    const parts = [];
    if (head?.kind === "counterbore") {
      parts.push(piece(-1, Math.min(head.depth!, end), head.diameter / 2, head.diameter / 2));
      if (head.depth! < end) parts.push(piece(0, end, radius, radius));
    } else {
      parts.push(piece(head ? 0 : -1, end, radius, radius));
      if (head) {
        const slope = Math.tan(head.angle! / 2);
        parts.push(piece(-1, (head.diameter / 2 - radius) / slope, head.diameter / 2 + slope, radius));
      }
    }
    if (blind && row.tipAngle > 0) parts.push(piece(end, end + radius / Math.tan(row.tipAngle / 2), radius, 0));
    const tool = Manifold.union(parts).rotate(0, tilt, 0);
    let body = Manifold.cube([width, depth, height]);
    for (const point of row.points) body = body.subtract(tool.translate(point[0]!, point[1]!, height));
    expect(Math.abs(body.volume() - row.volume), row.name).toBeLessThanOrEqual(2e-4);
  }
});
