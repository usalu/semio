import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import law from "../🧫️fixtures/🕳️hole-contacts/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;

const drill = (segments: number, radius: number, length: number) => Manifold.cylinder(length, radius, radius, segments);

function volume(row: (typeof law.cases)[number], segments: number) {
  const radius = row.diameter / 2;
  const points = row.points as number[][];
  if (row.body.kind === "sphere") return Manifold.sphere(row.body.radius!, segments).subtract(drill(segments, radius, 3 * row.body.radius!).rotate(90, 0, 0).translate(0, 1.5 * row.body.radius!, 0)).volume();
  if (row.body.kind === "cylinder") return Manifold.cylinder(row.body.height!, row.body.radius!, row.body.radius!, segments).subtract(drill(segments, radius, 4 * row.body.radius!).rotate(90, 0, 0).translate(0, 2 * row.body.radius!, points[0]![2]!)).volume();
  const [width, depth, height] = row.body.size as [number, number, number];
  let body = Manifold.cube([width, depth, height]);
  if (row.body.fillet) {
    const round = row.body.fillet.radius;
    const spindle = drill(segments, round, depth).rotate(-90, 0, 0).translate(width - round, 0, height - round);
    body = body.subtract(Manifold.cube([round, depth, round]).translate(width - round, 0, height - round).subtract(spindle));
  }
  for (const point of points) {
    body = body.subtract(drill(segments, radius, height + 2).translate(point[0]!, point[1]!, -1));
    if (row.head) body = body.subtract(drill(segments, row.head.diameter / 2, row.head.depth + 1).translate(point[0]!, point[1]!, height - row.head.depth));
  }
  return body.volume();
}

for (const row of law.cases) {
  test(`manifold reproduces the reference volume of ${row.name}`, () => {
    const extrapolated = (4 * volume(row, 1024) - volume(row, 512)) / 3;
    expect(Math.abs(extrapolated - row.volume)).toBeLessThanOrEqual(law.tolerance / 10);
  });
}
