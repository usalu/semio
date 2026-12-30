import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";
import schema from "./transition-candidate.schema.json";

const path = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/⚙️engine/🔭️derived-replay/🔏️replay-probe/transition-candidate.json");
const fixture = JSON.parse(readFileSync(path, "utf8"));

test("transition candidates have nine schema-valid and independently classified cases", () => {
 expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
 expect(new Set(fixture.cases.map((row: any) => row.id)).size).toBe(9);
 const modes = new Map([[0, ["none", false, false, false]], [1, ["actor", false, false, false]], [2, ["none", false, true, false]], [3, ["missing", false, false, false]], [4, ["payload", false, false, false]], [5, ["none", true, false, false]], [6, ["none", false, true, true]]]);
 const db = new Database(":memory:");
 try {
  db.exec("create table transitions (id text not null, actor text not null, payload blob not null)");
  for (const row of fixture.cases) {
   expect([row.mutation, row.extraDuplicate, row.cancelled, row.invalidated], row.id).toEqual(modes.get(row.mode));
   db.exec("delete from transitions");
   db.query("insert into transitions values (?, ?, ?)").run("transition-1", "actor-a", Uint8Array.of(1,2));
   if (row.extraDuplicate) db.query("insert into transitions values (?, ?, ?)").run("transition-1", "actor-a", Uint8Array.of(1,2));
   const id = row.mutation === "missing" ? "transition-missing" : "transition-1";
   const actor = row.mutation === "actor" ? "actor-b" : "actor-a";
   const payload = row.mutation === "payload" ? Uint8Array.of(42) : Uint8Array.of(1,2);
   const result = db.query<{n:number; equal:number}, [string, string, Uint8Array]>("select count(*) n, coalesce(max(actor = ?2 and payload = ?3), 0) equal from transitions where id = ?1").get(id, actor, payload)!;
   const classification = row.cancelled ? "Cancelled" : result.n === 0 ? "Absent" : result.n > 1 ? "Ambiguous" : result.equal ? "Exact" : "Different";
   expect(classification, row.id).toBe(row.result);
   expect(row.beforeClose, row.id).toBeNull();
   expect(row.zeroCopyBlocked, row.id).toBe(true);
   if (row.invalidated) expect(row.cancelled, row.id).toBe(true);
  }
 } finally { db.close(); }
});
