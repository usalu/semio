import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { SHARD_FAULT_INJECTION_KEY, SHARD_WORKER_FAULT_INJECTION_PARAM, stampShardWorkerDiagnostics } from "../../../🎭️actor/🩺️diagnostics/🟦️.ts";

test("a step waits only while it fits a whole turn and patience lasts", async () => {
  const law = await Bun.file(new URL("../🧫️fixtures/🔣️.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("../🧬️schema/🔣️.json", import.meta.url)).json();
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const verdict = db.query(
      "SELECT CASE WHEN NOT (?5>0 AND ?6>=?1 AND ?7>=?2 AND ?8>=?3 AND ?9>=?4) THEN 'turn.demand-exceeds-turn' WHEN ?10>=?11 THEN 'turn.stalled' ELSE 'wait' END AS verdict",
    );
    for (const row of law.verdicts) expect({ name: row.name, ...(verdict.get(...row.need, ...row.turn, row.idle, law.idleLimit) as object) }).toEqual({ name: row.name, verdict: row.verdict });
  } finally {
    db.close();
  }
});

test("every listed failure is injected once at its own operation", async () => {
  const law = await Bun.file(new URL("../💉️injection/🧫️fixtures/🔣️.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("../💉️injection/🧬️schema/🔣️.json", import.meta.url)).json();
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE pending(site TEXT, owner TEXT)");
    for (const entry of (law.list as string).split(",")) {
      const [site, ...owner] = entry.trim().split(":");
      if (site && owner.join(":")) db.run("INSERT INTO pending VALUES (?1,?2)", [site, owner.join(":")]);
    }
    const take = db.query("DELETE FROM pending WHERE rowid=(SELECT min(rowid) FROM pending WHERE site=?1 AND owner IN (?2,'*')) RETURNING 1");
    for (const row of law.takes) expect({ ...row, injected: take.all(row.site, row.owner).length === 1 }).toEqual(row);
  } finally {
    db.close();
  }
});

test("a stored injection list reaches the shard worker on its url and names the guest's own variable", async () => {
  const law = await Bun.file(new URL("../💉️injection/🧫️fixtures/🔣️.json", import.meta.url)).json();
  const url = new URL(stampShardWorkerDiagnostics("/worker.js?v=1", false, law.list), "http://host.localhost");
  expect([url.searchParams.get("v"), url.searchParams.get(SHARD_WORKER_FAULT_INJECTION_PARAM)]).toEqual(["1", law.list]);
  expect(stampShardWorkerDiagnostics("/worker.js", false, "")).toBe("/worker.js");
  expect(await Bun.file(new URL("../💉️injection/🦀️.rs", import.meta.url)).text()).toContain(`"${SHARD_FAULT_INJECTION_KEY}"`);
});
