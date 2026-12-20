import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readyStageQuietV1, readyStageWatchV1, type ReadyStageWatchV1 } from "../🟦️.ts";
import { READY_FLUX_POLICY_V1 as policy } from "../../🌬️source-in-flux/🟦️.ts";
import fixture from "./🔣️quiet.json" with { type: "json" };

test("only observed dependency changes delay a stage, within both authored time bounds", () => {
  using db = new Database(":memory:");
  const wait = db.query<{ milliseconds: number }, [number, number | null, number | null, number, number, number]>(
    "SELECT coalesce(max(0, min(?4 - (?1 - ?2), ?5 - (?1 - ?3), ?6)), 0) AS milliseconds",
  );
  let watch: ReadyStageWatchV1 | undefined;
  for (const step of fixture.steps) {
    watch = readyStageWatchV1(watch, { digest: step.digest, doneDigest: step.done ?? undefined, now: step.at });
    expect(watch).toEqual({ digest: step.digest, changedMs: step.changed ?? undefined, staleSinceMs: step.since ?? undefined });
    const sql = wait.get(step.at, step.changed, step.since, policy.settleMilliseconds, policy.settleMaximumMilliseconds, policy.settlePollMilliseconds);
    expect(sql?.milliseconds).toBe(step.wait);
    expect(readyStageQuietV1({ watch, now: step.at })).toBe(step.wait);
  }
  const cap = fixture.cap;
  watch = { digest: "active", changedMs: cap.changed, staleSinceMs: cap.since };
  for (const [now, expected] of [[cap.before, 1], [cap.at, 0]] as const) {
    expect(wait.get(now, cap.changed, cap.since, policy.settleMilliseconds, policy.settleMaximumMilliseconds, policy.settlePollMilliseconds)?.milliseconds).toBe(expected);
    expect(readyStageQuietV1({ watch, now })).toBe(expected);
  }
});
