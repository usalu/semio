/** 🧵️ Handed-back jobs settle one at a time in arrival order, and a withdrawn one with the host's answer. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import law from "./🧫️fixtures/🔣️.json";
import schema from "./🧬️schema/🔣️.json";

test("the neutral queues settle in arrival order under an independent queue", () => {
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const queue of law.queues) {
      db.run("CREATE TABLE queued (arrival INTEGER PRIMARY KEY AUTOINCREMENT, job INTEGER, withdrawn INTEGER)");
      for (const job of queue.jobs) db.query("INSERT INTO queued (job, withdrawn) VALUES (?1, ?2)").run(job.job, Number(job.withdrawnAfterSteps !== null));
      const settled = db.query("SELECT job, CASE WHEN withdrawn THEN 'withdrawn' ELSE 'output' END AS outcome FROM queued ORDER BY arrival LIMIT ?1").all(law.slots);
      expect(settled, queue.name).toEqual(queue.settled);
      db.run("DROP TABLE queued");
    }
  } finally {
    db.close();
  }
});
