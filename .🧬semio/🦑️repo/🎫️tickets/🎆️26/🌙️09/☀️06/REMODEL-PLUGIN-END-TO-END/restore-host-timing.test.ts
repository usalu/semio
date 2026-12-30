import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./restore-host-timing-fixture.json";
import { createRestoreHostTiming } from "./restore-host-timing.ts";

test("bounded host timing separates phases and measures against SQLite", () => {
  let clock = 0;
  const timing = createRestoreHostTiming(true, () => clock);
  const db = new Database(":memory:");
  db.run("CREATE TABLE spans (phase TEXT, metric TEXT, elapsed REAL)");
  for (const row of fixture) {
    clock = row.start;
    const done = timing.start(row.phase, row.metric);
    clock = row.end;
    done();
    const phase = row.phase === "unrecognized" ? "other" : row.phase;
    db.run("INSERT INTO spans VALUES (?, ?, ?)", [phase, row.metric, row.end - row.start]);
  }
  const expected = db.query("SELECT phase, metric, count(*) AS count, sum(elapsed) AS totalMs, max(elapsed) AS maxMs FROM spans GROUP BY phase, metric ORDER BY phase, metric").all();
  expect(timing.snapshot().sort((a, b) => a.phase.localeCompare(b.phase) || a.metric.localeCompare(b.metric))).toEqual(expected);
  const done = timing.start("page", "poll");
  clock += 2;
  done(); done();
  expect(timing.snapshot().find((row) => row.phase === "page" && row.metric === "poll")?.count).toBe(3);
  db.close();
});

test("disabled timing does not read the clock or retain values", () => {
  const timing = createRestoreHostTiming(false, () => { throw Error("unexpected clock read"); });
  timing.start("page", "poll")();
  expect(timing.snapshot()).toEqual([]);
});

test("unknown labels cannot grow the aggregate or retain input", () => {
  let clock = 0;
  const timing = createRestoreHostTiming(true, () => clock++);
  for (let i = 0; i < 10_000; i++) timing.start(`untrusted-${i}`, `metric-${i}`)();
  expect(timing.snapshot()).toEqual([{ phase: "other", metric: "other", count: 10_000, totalMs: 10_000, maxMs: 1 }]);
  const first = timing.snapshot();
  first[0]!.count = 0;
  expect(timing.snapshot()[0]!.count).toBe(10_000);
});
