import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("retired intent keeps its source and queued command until retirement", () => {
  const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
  const fixture = JSON.parse(readFileSync(root + "/🧵️instance/📨️dispatch/📥️staging/📣️host-event-routing/🧪️tests/🔣️.json", "utf8"));
  const rows = fixture.routeScripts.intentRetirementPreservesCommandQueueUntilSourceCloses;
  const db = new Database(":memory:");
  db.run("CREATE TABLE lease (holder TEXT, orphaned INTEGER NOT NULL); INSERT INTO lease VALUES (NULL, 0); CREATE TABLE queue (position INTEGER PRIMARY KEY, route TEXT UNIQUE)");
  for (const [op, arg, pending, expected] of rows) {
    const state = db.query("SELECT holder, orphaned FROM lease").get() as { holder: string | null, orphaned: number };
    if (op === "claim") {
      const head = db.query("SELECT route FROM queue ORDER BY position LIMIT 1").get() as { route: string } | null;
      const held = state.holder === arg && !state.orphaned;
      if (!held && !state.holder && !pending && (!head || head.route === arg)) { db.query("DELETE FROM queue WHERE route = ?").run(arg); db.query("UPDATE lease SET holder = ?").run(arg); }
      else if (!held && state.holder !== arg) db.query("INSERT OR IGNORE INTO queue (route) VALUES (?)").run(arg);
      expect(held).toBe(expected);
    } else if (op === "retire") {
      const affected = !!state.holder?.endsWith("/" + arg);
      if (affected) db.run(pending ? "UPDATE lease SET orphaned = 1" : "UPDATE lease SET holder = NULL");
      expect(affected).toBe(expected);
    } else if (op === "orphaned") expect(!!state.orphaned).toBe(arg);
    else if (op === "queued") expect(!!db.query("SELECT 1 FROM queue WHERE route = ?").get(arg)).toBe(pending);
    else if (op === "releaseOrphan") { expect(!!state.orphaned).toBe(arg); db.run("UPDATE lease SET holder = NULL, orphaned = 0"); }
    else throw new Error("unknown operation " + op);
  }
  db.close();
});

test("mounted entrypoints use the shared lease and removed stale source methods", () => {
  const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
  const actions = readFileSync(root + "/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs", "utf8");
  const app = readFileSync(root + "/🧵️instance/🔌️plugin-app-impl/🦀️.rs", "utf8");
  const lease = readFileSync(root + "/🧵️instance/📨️dispatch/📥️staging/📣️host-event-routing/🦀️.rs", "utf8");
  expect(actions).not.toMatch(/original_typed_command\.(?:abandon|abandoned|held_by_intent)\(/);
  for (const route of ["Intent", "Command"]) expect(app).toContain("capture_command_host_event_route(semio_plugin_instance_dispatch::host_event_routing::CommandRoute::" + route);
  expect(lease).toContain("let free=self.holder.is_none()&&!pending");
  expect(lease).toContain("if command_source_pending{changed|=!self.orphaned;self.orphaned=true}");
});
