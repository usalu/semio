/** ⏱️ The worker-owned drive yields to the event loop by elapsed time, never once per poll. */
import { expect, test } from "bun:test";
import { SHARD_TURN_DRIVE_STEP_CEILING, SHARD_TURN_DRIVE_YIELD_SLICE_MS } from "../../🧾️contract/🟦️.ts";
import { shardWorkerDrivePacingSource } from "../../🧵️shard-worker-source/🚦️request-beats-and-drive-pacing/🟦️.ts";
import { shardWorkerMessageHandlerSource } from "../../🧵️shard-worker-source/📨️message-handler/🟦️.ts";

const dueFor = (): ((elapsedMs: number) => boolean) =>
  new Function(`const DRIVE_STEP_CEILING = ${SHARD_TURN_DRIVE_STEP_CEILING}; const DRIVE_YIELD_SLICE_MS = ${SHARD_TURN_DRIVE_YIELD_SLICE_MS}; ${shardWorkerDrivePacingSource()}; return shardDriveYieldDue;`)() as (elapsedMs: number) => boolean;

test("a yield is due exactly when a whole slice has elapsed", () => {
  const due = dueFor();
  expect(due(0)).toBe(false);
  expect(due(SHARD_TURN_DRIVE_YIELD_SLICE_MS - 0.001)).toBe(false);
  expect(due(SHARD_TURN_DRIVE_YIELD_SLICE_MS)).toBe(true);
  expect(due(Number.NaN)).toBe(true);
});

test("a drive of cheap polls yields once per slice, not once per poll", () => {
  const due = dueFor();
  let clock = 0;
  let sliceStarted = 0;
  let yields = 0;
  const polls = 1_000;
  for (let poll = 0; poll < polls; poll += 1) {
    if (due(clock - sliceStarted)) { yields += 1; sliceStarted = clock; }
    clock += 0.125;
  }
  expect(yields).toBe(Math.floor((polls * 0.125) / SHARD_TURN_DRIVE_YIELD_SLICE_MS));
  expect(yields).toBeLessThan(polls / 10);
});

test("the drive loop awaits its yield only behind the slice predicate", () => {
  const handler = shardWorkerMessageHandlerSource();
  expect(handler.match(/await driveYield\(\)/g)?.length).toBe(1);
  expect(handler).toMatch(/if \(shardDriveYieldDue\(performance\.now\(\) - sliceStartedMs\)\) \{[^}]*operationClockUs\(\)[\s\S]*?await driveYield\(\)/);
});
