import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🧫️lease.json";
import schema from "./🧫️lease.schema.json";
import { FolderArchivePersistenceV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

test("folder lease stays current through archive read and retries the newest write", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      let release!: () => void;
      const read = new Promise<void>(resolve => { release = resolve; });
      let writes = 0, accepted = 0, firstAccepted = false;
      const policy = new FolderArchivePersistenceV1(async current => {
        const index = ++writes;
        if (index === 1) await read;
        if (current()) { accepted++; if (index === 1) firstAccepted = true; }
      }, { now: () => 0, wait: async () => {} });
      const manualLease = policy.captureLease();
      const first = policy.published();
      if (row.transition !== "none") policy.suspend();
      if (row.transition === "forget-before-resume") policy.forget();
      if (row.transition === "resume-before-read" || row.transition === "resume-and-publish" || row.transition === "forget-before-resume") await policy.resume();
      const trailing = row.transition === "resume-and-publish" ? policy.published() : Promise.resolve();
      release();
      await first;
      await trailing;
      if (row.transition === "resume-after-read") await policy.resume();
      const oracle = db.query("SELECT ? = 0 AND ? = 1 AS accepted").get(Number(row.transition !== "none"), 1) as { accepted: number };
      expect(Boolean(oracle.accepted)).toBe(row.firstAccepted);
      expect(firstAccepted).toBe(row.firstAccepted);
      expect(manualLease()).toBe(Boolean(oracle.accepted));
      expect(writes).toBe(row.writes);
      expect(accepted).toBe(row.transition === "forget-before-resume" ? 0 : 1);
    }
  } finally { db.close(); }
});
