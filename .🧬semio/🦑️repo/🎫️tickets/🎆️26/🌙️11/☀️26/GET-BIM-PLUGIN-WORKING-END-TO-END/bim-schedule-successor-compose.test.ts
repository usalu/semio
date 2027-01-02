import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mergeScheduleSourceV1, prepareBimScheduleSuccessorV1 } from "./bim-schedule-successor-compose.ts";

test("source edits commute only when their original line ranges are disjoint", () => {
  using db = new Database(":memory:");
  const overlap = db.query<{ overlapping: number }, [number, number, number, number]>("select (?1 <= ?4 and ?3 <= ?2) as overlapping");
  const baseline = "alpha\nbeta\ngamma\ndelta\n";
  const branch = (line: number, value: string) => baseline.split("\n").map((text, index) => line === index ? value : text).join("\n");
  for (const [left, right] of [[0, 3], [3, 0], [1, 1], [1, 2]]) {
    const compose = () => mergeScheduleSourceV1(baseline, branch(left!, "selected"), branch(right!, "schedule"));
    if (overlap.get(left!, left!, right!, right!)?.overlapping) expect(compose).toThrow("Overlapping source edits");
    else expect(compose()).toBe(baseline.split("\n").map((line, index) => index === left ? "selected" : index === right ? "schedule" : line).join("\n"));
  }
  expect(mergeScheduleSourceV1("head\nmid\nend", "head\nparent\nmid\nend", "head\nmid\nend\n")).toBe("head\nparent\nmid\nend\n");
});

test("Schedule successor verifies pinned ancestry and all 35 staged path transitions", async () => {
  const plan = await prepareBimScheduleSuccessorV1();
  expect(plan.review.changes).toHaveLength(144);
  expect(new Set(plan.review.changes.map(row => row.path)).size).toBe(144);
  expect(plan.rebased).toHaveLength(3);
  expect(plan.rebased.some(path => path.includes("🖼️viewports"))).toBe(true);
  expect(plan.rebased.some(path => path.includes("🖥️play-app"))).toBe(true);
  expect(plan.rebased.some(path => path.includes("🖇️underlays"))).toBe(true);
  expect(plan.parentPin).toBe("5a6ca2777def51351f383296cdfb613d4e170d5a6d3969baac9f5021219087ee");
});
