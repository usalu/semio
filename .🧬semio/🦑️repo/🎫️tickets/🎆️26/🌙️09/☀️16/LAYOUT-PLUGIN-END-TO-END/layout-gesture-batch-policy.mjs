import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { deepStrictEqual } from "node:assert";
const [fixturePath, sourcePath] = process.argv.slice(2);
const { capacity, gestures, expected } = JSON.parse(readFileSync(fixturePath, "utf8"));
const { createGestureSampleLaneV1 } = await import(pathToFileURL(resolve(sourcePath)).href);

for (const [mode, expectedCalls] of Object.entries(expected)) {
  const calls = [];
  let release;
  const blocked = new Promise(resolve => { release = resolve; });
  const lane = createGestureSampleLaneV1({
    maxBatch: capacity,
    overflow: mode === "newest" ? mode : undefined,
    send(item) {
      calls.push(item.phase === "live" ? ["live", item.samples] : [item.phase, item.sample]);
      if (calls.length === 1) return blocked;
    },
  });
  for (const [index, points] of gestures.entries()) {
    if (index > 0) lane.after(() => { calls.push(["task"]); });
    lane.begin(index + 1, 0, undefined);
    for (const point of points) lane.offer(point);
    lane.end(points.at(-1), undefined);
  }
  deepStrictEqual(calls, [["begin", 0]]);
  release();
  await new Promise(resolve => setTimeout(resolve, 0));
  deepStrictEqual(calls, expectedCalls, mode);
  deepStrictEqual(lane.owed(), 0, mode);
  console.log(mode, JSON.stringify(calls));
}
