import {expect, test} from "bun:test";
import {SqliteDatabaseV1 as Database} from "../../../../../../../🔨️modules/⚙️runtime/🗃️sqlite/🟦️.ts";
import {HOST_WARDEN_POLICY_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {healthBusyV1} from "../🏃️round/🟦️.ts";
import cases from "./host-pressure.json";

test.each(cases)("$name", async row => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`SELECT CASE
      WHEN json_extract(?1, '$.hold') = 1 AND ?2 - json_extract(?1, '$.atMs') <= ?3
        AND (json_extract(?1, '$.level') = 'danger'
          OR json_extract(?1, '$.host.availableMegabytes') - ?4 < json_extract(?1, '$.guardMegabytes'))
      THEN 1 WHEN EXISTS (SELECT 1 FROM json_each(?6) WHERE json_extract(value, '$.request.priority') NOT IN ('background', 'speculative', 'lent', 'tooling'))
      THEN 1 ELSE EXISTS (
        SELECT 1 FROM (
          SELECT value FROM json_each(?5, '$.queued')
          UNION ALL SELECT value FROM json_each(?5, '$.running')
        ) AS job
        WHERE json_extract(job.value, '$.priority') <> 'background'
          AND (json_array_length(job.value, '$.agents') = 0 OR EXISTS (
            SELECT 1 FROM json_each(job.value, '$.agents') AS agent WHERE agent.value <> 'compile-health'))
      ) END AS busy`);
    const match = oracle.get(JSON.stringify(row.warden), row.now, HOST_WARDEN_POLICY_V1.staleMilliseconds, HOST_WARDEN_POLICY_V1.holdMinimumMegabytes, JSON.stringify(row.scheduler), JSON.stringify(row.waiters ?? [])) as {busy: number};
    expect(Boolean(match.busy)).toBe(row.busy);

    let reads = 0;
    const state = row.warden as ReturnType<NonNullable<NonNullable<Parameters<typeof healthBusyV1>[1]>["state"]>>;
    const environment = new Proxy({}, {get: () => { throw new Error("test refuses access to the live scheduler"); }});
    const busy = await healthBusyV1(environment, {
      now: () => row.now,
      state: () => state,
      waiters: () => row.waiters ?? [],
      grants: () => [],
      scheduler: async () => { reads++; return row.scheduler; },
    });
    expect(busy).toBe(row.busy);
    expect(reads).toBe(row.schedulerReads);
  } finally { db.close(); }
});
