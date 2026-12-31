import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import law from "./🧫️persistence-admission.json";

test("archive custody is distinct from absent or refused admission", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table archives (id text primary key, custody text not null)");
    const put = db.query("insert into archives values (?, ?)");
    const read = db.query("select custody from archives where id = ?");
    expect(read.get("missing")).toBeNull();
    put.run("retry", law.cases.missingBlob);
    expect(read.get("retry")).toEqual({ custody: law.cases.missingBlob });
    db.query("update archives set custody = ? where id = ?").run(law.cases.stored, "retry");
    expect(read.get("retry")).toEqual({ custody: law.cases.stored });
    expect(() => put.run("retry", law.cases.duplicate)).toThrow();
    expect(read.get("rejected")).toBeNull();
  } finally { db.close(); }
});

test("atomic unknown and structural rows refuse before archive admission", async () => {
  const source = await Bun.file(new URL("../../🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs", import.meta.url)).text();
  const start = source.indexOf("async fn persist_atomic_operations");
  const end = source.indexOf("pub async fn persist_received", start);
  const body = source.slice(start, end);
  const guard = body.indexOf("semio_os_spr::is_history_transition(envelope)");
  expect(body).toContain("envelope.document_id.0 != self.document_id");
  expect(body).toContain("envelope.diff.schema.0 != self.schema");
  expect(guard).toBeGreaterThanOrEqual(0);
  expect(body.indexOf("self.admit_authored_references")).toBeGreaterThan(guard);
  expect(body.indexOf("self.persist_operations")).toBeGreaterThan(guard);
});
