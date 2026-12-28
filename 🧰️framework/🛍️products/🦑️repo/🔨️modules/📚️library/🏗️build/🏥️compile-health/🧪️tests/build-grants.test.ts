import {expect, test} from "bun:test";
import {SqliteDatabaseV1 as Database} from "../../../../../../../🔨️modules/⚙️runtime/🗃️sqlite/🟦️.ts";
import {healthBuildRunningV1,healthBusyV1} from "../🏃️round/🟦️.ts";
import policy from "../🔣️.json";
import vectors from "./build-grants.json";

test.each(vectors.cases)("$name", async row => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`WITH RECURSIVE
      process(pid, ppid, name) AS (SELECT json_extract(value, '$.pid'), json_extract(value, '$.ppid'), replace(json_extract(value, '$.name'), '.exe', '') FROM json_each(?1)),
      own(pid) AS (SELECT ?4 UNION SELECT process.pid FROM process JOIN own ON process.ppid = own.pid),
      tree(pid) AS (
        SELECT process.pid FROM process JOIN json_each(?2) AS held ON json_extract(held.value, '$.pid') = process.pid
          WHERE json_extract(held.value, '$.priority') = json_extract(?3, '$.priority')
            AND json_extract(held.value, '$.operation') NOT IN (SELECT value FROM json_each(?3, '$.idleOperations'))
            AND process.pid NOT IN (SELECT pid FROM own)
        UNION SELECT process.pid FROM process JOIN tree ON process.ppid = tree.pid)
      SELECT EXISTS (SELECT 1 FROM tree JOIN process USING (pid) WHERE tree.pid NOT IN (SELECT pid FROM own) AND process.name IN (SELECT value FROM json_each(?3, '$.compilers'))) AS busy`);
    const match = oracle.get(JSON.stringify(row.processes), JSON.stringify(row.grants), JSON.stringify(policy.busy), vectors.self) as {busy: number};
    expect(Boolean(match.busy)).toBe(row.busy);
    expect(healthBuildRunningV1(row.grants, row.processes, vectors.self)).toBe(row.busy);
    const busy = await healthBusyV1({}, {
      now: () => 1,
      self: vectors.self,
      state: () => null as never,
      waiters: () => [],
      grants: () => row.grants,
      processes: async () => row.processes,
      scheduler: async () => ({queued: [], running: []}),
    });
    expect(busy).toBe(row.busy);
  } finally { db.close(); }
});
