/** 📈️ Law: nothing is kept or computed unless a page asks, rows carry reason and duration, and the log stays bounded. */
import { expect, test } from "bun:test";
import { CROSSING_LOG_CAPACITY_V1, noteCrossingV1, type CrossingLogRowV1 } from "../🟦️.ts";

const held = globalThis as { __semioCrossingLog?: CrossingLogRowV1[] };

test("an unmeasured page pays no detail and keeps no row", () => {
  delete held.__semioCrossingLog;
  let asked = 0;
  noteCrossingV1("a#1", "turn", 0, () => { asked++; return ""; }, 5);
  expect(asked).toBe(0);
});

test("a measuring page reads reason, duration and detail, the newest rows only", () => {
  const log: CrossingLogRowV1[] = held.__semioCrossingLog = [];
  noteCrossingV1("a#1", "pause", 10, () => "idle", 35);
  expect(log).toEqual([{ atMs: 10, actorId: "a#1", reason: "pause", ms: 25, detail: "idle" }]);
  for (let row = 0; row < CROSSING_LOG_CAPACITY_V1; row++) noteCrossingV1("a#1", "turn", row, undefined, row);
  expect(log).toHaveLength(CROSSING_LOG_CAPACITY_V1);
  expect(log[0]!.reason).toBe("turn");
  delete held.__semioCrossingLog;
});
