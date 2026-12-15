import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import fixture from "./interaction-permit.json";
const root = new URL("../../../../../../../", import.meta.url);
const route = readFileSync(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs", root), "utf8");
const render = readFileSync(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs", root), "utf8");
test("reserved selection retains its commit authority at both boundaries", () => {
 const caller=route.slice(route.indexOf("async fn commit_framework_shared_host_route"));
 const callee=render.slice(render.indexOf("pub async fn dispatch_interaction_action"),render.indexOf("async fn apply_interaction_verb"));
 expect(caller.indexOf("validate_framework_reserved_commit")).toBeGreaterThan(-1);
 expect(caller.indexOf("validate_framework_reserved_commit")).toBeLessThan(caller.indexOf("dispatch_interaction_action"));
 expect(caller).toContain("dispatch_interaction_action(action, args, meta, permit, identity)");
 expect(callee).toContain("permit: &FrameworkReservedCommitPermit");
 expect(callee.indexOf("validate_framework_reserved_commit")).toBeGreaterThan(-1);
 expect(callee.indexOf("validate_framework_reserved_commit")).toBeLessThan(callee.indexOf("apply_interaction_verb"));
 const db=new Database(":memory:");
 try { db.run("CREATE TABLE boundary (position INTEGER, step TEXT)"); for(const [i,step] of fixture.ordered.entries()) db.run("INSERT INTO boundary VALUES (?, ?)",[i,step]); expect(db.query("SELECT group_concat(step, ',') AS trace FROM (SELECT step FROM boundary ORDER BY position)").get()).toEqual({trace:"validate_framework_reserved_commit,dispatch_interaction_action,apply_interaction_verb"}); } finally { db.close(); }
});
