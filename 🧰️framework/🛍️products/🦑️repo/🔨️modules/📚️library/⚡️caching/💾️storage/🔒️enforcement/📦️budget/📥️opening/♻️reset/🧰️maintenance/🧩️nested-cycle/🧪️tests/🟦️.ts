import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { withTemporarilyDetachedNativeImageChildrenV1 } from "../🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

test("nested reclaim holds every lease and restores each attempted detach in reverse order", async () => {
  using oracle = new Database(":memory:");
  const reverse = oracle.query("SELECT value FROM json_each(?) WHERE value LIKE 'detach:%' ORDER BY key DESC");
  for (const row of cases) {
    const children = [{ id: "b", leaseResource: "lease:b" }, { id: "a", leaseResource: "lease:a" }];
    const mounted = new Set(children.map(child => child.id));
    const trace: string[] = [];
    let cancelled = false;
    const run = withTemporarilyDetachedNativeImageChildrenV1(children, {
      check: () => { if (cancelled) throw Error("cancelled"); },
      async acquire(child) {
        trace.push("lock:" + child.id);
        if (row.blocked === child.id) throw Error("held");
        return () => { trace.push("unlock:" + child.id); };
      },
      async validate() {
        trace.push("validate");
        if (row.foreign) throw Error("foreign");
      },
      async detach(child) {
        trace.push("detach:" + child.id);
        if (row.detachBefore === child.id) throw Error("detach-before");
        mounted.delete(child.id);
        if (row.cancelOn === child.id) cancelled = true;
        if (row.detachAfter === child.id) throw Error("detach-after");
      },
      async restore(child) {
        trace.push("restore:" + child.id);
        if (row.restoreFail === child.id) throw Error("restore");
        mounted.add(child.id);
      },
    }, async () => {
      trace.push("parent");
      if (row.parentFail) throw Error("parent");
      return 17;
    });
    let outcome: unknown;
    try { outcome = await run; } catch (error) {
      outcome = error instanceof AggregateError ? error.errors.map(cause => cause.message) : (error as Error).message;
    }
    expect(outcome).toEqual(row.outcome);
    expect(trace).toEqual(row.trace);
    expect([...mounted].sort()).toEqual(row.mounted);
    const restored = (reverse.all(JSON.stringify(trace)) as { value: string }[]).map(entry => entry.value.replace("detach:", "restore:"));
    expect(trace.filter(step => step.startsWith("restore:"))).toEqual(restored);
  }
});
