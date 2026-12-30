import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import rows from "./patch-lock.cases.json";
import schema from "./patch-lock.schema.json";
import receiptSchema from "./patch-lock.receipt.schema.json";
import receipt from "./patch-lock.receipt.example.json";

type Fault = typeof rows.cases[number]["fault"];
type Ports = { verifyPatch(): void; plan(): string[]; readBase(path: string): string; generate(path: string): string; check(path: string, value: string): void; publish(rows: readonly { path: string; before: string; after: string }[]): void; cancelled(): boolean };
function proposal(p: Ports) {
  p.verifyPatch();
  const paths = p.plan().sort(), before = paths.map(path => p.readBase(path));
  const output = paths.map((path, i) => { if (p.cancelled()) throw Error("cancel"); const after = p.generate(path); p.check(path, after); return { path, before: before[i]!, after }; });
  if (p.cancelled()) throw Error("cancel");
  p.verifyPatch();
  for (const row of output) if (p.readBase(row.path) !== row.before) throw Error("lock drift");
  p.publish(output);
}
test("proposal contract: no partial publication across failures", () => {
  expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
  expect(new Ajv({ strict: true }).validate(receiptSchema, receipt)).toBe(true);
  const db = new Database(":memory:");
  try { for (const row of rows.cases) expect(db.query("select ? = ? as expected").get(row.published ? 1 : 0, row.fault === "none" ? 1 : 0)).toEqual({ expected: 1 }); } finally { db.close(); }
  for (const row of rows.cases) {
    const events: string[] = [], published: unknown[] = []; let checks = 0, reads = 0;
    const fail = (fault: Fault) => { if (row.fault === fault) throw Error(fault); };
    const p: Ports = {
      verifyPatch() { events.push("verify"); if (++checks === 2) fail("patch-drift"); },
      plan() { events.push("plan"); return ["b/Cargo.lock", "a/Cargo.lock"]; },
      readBase(path) { events.push("read:" + path); if (++reads > 2 && row.fault === "lock-drift") return "changed"; return "before:" + path; },
      generate(path) { events.push("generate:" + path); fail("resolver"); return "after:" + path; },
      check(path) { events.push("check:" + path); fail("lock-check"); },
      cancelled() { return row.fault === "cancel"; },
      publish(value) { events.push("publish"); fail("publish"); published.push(value); },
    };
    try { proposal(p); } catch {}
    expect(published.length).toBe(row.published ? 1 : 0);
    if (row.published) {
      expect(events).toEqual(["verify", "plan", "read:a/Cargo.lock", "read:b/Cargo.lock", "generate:a/Cargo.lock", "check:a/Cargo.lock", "generate:b/Cargo.lock", "check:b/Cargo.lock", "verify", "read:a/Cargo.lock", "read:b/Cargo.lock", "publish"]);
      expect(published[0]).toEqual([{ path: "a/Cargo.lock", before: "before:a/Cargo.lock", after: "after:a/Cargo.lock" }, { path: "b/Cargo.lock", before: "before:b/Cargo.lock", after: "after:b/Cargo.lock" }]);
    }
  }
});
