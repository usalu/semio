import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { formatSchedulerSnapshotV1, replaySchedulerV1, schedulerLiveViewV1, schedulerSnapshotV1, SCHEDULER_POLICY_V1, type SchedulerEventV1 } from "../../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import lifecycle from "./query-lifecycle.json" with { type: "json" };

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

test("a scheduler query projects losses and deadlines without starting queued work",()=>{
  const state=replaySchedulerV1(SCHEDULER_POLICY_V1,lifecycle.events as SchedulerEventV1[]);
  const host={budgetMegabytes:lifecycle.budget,ownerOf:(process:{pid:number})=>lifecycle.deadPids.includes(process.pid)?"gone" as const:"alive" as const};
  const seen=schedulerSnapshotV1(SCHEDULER_POLICY_V1,schedulerLiveViewV1(SCHEDULER_POLICY_V1,state,lifecycle.now,host),lifecycle.now,host);
  using database=new Database(":memory:");
  const oracle=database.query("select key as id, value as exit from json_each(?1) order by key").all(JSON.stringify(lifecycle.expected.finished));
  expect(seen.running.map(row=>row.jobId)).toEqual(lifecycle.expected.running);
  expect(seen.queued.map(row=>row.jobId)).toEqual(lifecycle.expected.queued);
  expect(seen.finished.map(row=>({id:row.jobId,exit:row.exit})).sort((a,b)=>a.id.localeCompare(b.id))).toEqual(oracle);
  expect(Object.keys(state.jobs).length).toBe(5);
});
