import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { formatSchedulerSnapshotV1, replaySchedulerV1, schedulerSnapshotV1, SCHEDULER_POLICY_V1, type SchedulerEventV1 } from "../../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("the published scheduler snapshot agrees with the neutral queue and share oracle", () => {
  const state = replaySchedulerV1(SCHEDULER_POLICY_V1, fixture.events as SchedulerEventV1[]);
  const result = schedulerSnapshotV1(SCHEDULER_POLICY_V1, state, fixture.now, { budgetMegabytes: fixture.budget });
  using database = new Database(":memory:");
  const query = database.query(`SELECT key AS id FROM json_each(?1)
    WHERE value ->> '$.status' = 'queued'
    ORDER BY coalesce(value ->> '$.top',0) DESC,
      CASE value ->> '$.priority' WHEN 'interactive' THEN 2 WHEN 'agent' THEN 1 ELSE 0 END DESC`);
  const waiting = (query.all(JSON.stringify(state.jobs)) as {id: string}[]).map(row => row.id);
  expect(result.queued.map(job => job.jobId)).toEqual(fixture.expected.queued);
  expect(waiting).toEqual(fixture.expected.queued);
  expect(result.running[0]?.agents).toEqual(fixture.expected.agents);
  expect(formatSchedulerSnapshotV1("en", result)[0]).toBe(fixture.expected.en);
});
