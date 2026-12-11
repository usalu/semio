import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./wgpu-frame-samples.json";
import { collectFrameOwnerSamples } from "./wgpu-frame-samples.mjs";

test("extracts complete frame owner samples and preserves exact counters", () => {
  const samples = collectFrameOwnerSamples(fixture.lines);
  expect(samples).toEqual(fixture.expected);
  using db = new Database(":memory:");
  const row = db.query("select count(*) as count, sum(json_extract(value, '$.liveBuild')) as live, sum(json_extract(value, '$.awaitingRuntime')) as waiting from json_each(?)").get(JSON.stringify(samples));
  expect(row).toEqual({ count: 2, live: 1, waiting: 1 });
});

test("bounds retained samples to the latest observations", () => {
  const repeated = Array.from({ length: 70 }, (_, index) => ({ ...fixture.lines[0]!, t: index }));
  const samples = collectFrameOwnerSamples(repeated);
  expect(samples).toHaveLength(64);
  expect(samples[0]?.t).toBe(6);
  expect(samples.at(-1)?.t).toBe(69);
});
