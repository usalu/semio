import { expect, test } from "bun:test";
import { closeSync, existsSync, lstatSync, mkdtempSync, openSync, rmSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { physicalLockBackendV1 } from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { createFileSchedulerStoreV1 } from "../../💾️store/🟦️.ts";
import { SCHEDULER_POLICY_V1 } from "../../🟦️.ts";
import schedulerSchema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

test("the scheduler serializes writers and releases interrupted attempts on the same lock file", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  using oracle = new Database(":memory:");
  const expected = oracle.query("SELECT ?1='release' committed");
  const protocol = schedulerSchema.definitions.StoreProtocol.const;
  for (const row of fixture.cases) {
    const root = mkdtempSync(join(tmpdir(), "sched-lock-"));
    const path = join(root, protocol.lock), signal = new AbortController(), stopper = new Error("cancelled");
    const holder = physicalLockBackendV1();
    try {
      closeSync(openSync(path, "wx", 0o600));
      const before = lstatSync(path);
      holder.retain(path);
      expect(holder.tryLock("exclusive")).toBe(true);
      let bodyEntered = false;
      const store = createFileSchedulerStoreV1(root, SCHEDULER_POLICY_V1, {
        signal: signal.signal,
        host: () => ({ budgetMegabytes: 2000 }),
        onWait: () => {
          expect(bodyEntered).toBe(false);
          if (row.mode === "release") holder.close();
          else signal.abort(stopper);
        },
      });
      const attempted = store.transact((_state, at) => {
        bodyEntered = true;
        return { result: true, events: [{ type: "pruned", at }] };
      });
      if (row.committed) expect(await attempted).toBe(true);
      else await expect(attempted).rejects.toBe(stopper);
      expect(Boolean((expected.get(row.mode) as { committed: number }).committed)).toBe(row.committed);
      expect(existsSync(join(root, protocol.journal))).toBe(row.committed);
      expect(lstatSync(path).ino).toBe(before.ino);
    } finally {
      holder.close();
      rmSync(root, { recursive: true, force: true });
    }
  }
});
