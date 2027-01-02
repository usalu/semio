import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const core = resolve("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay");
const { TextOverlaySession } = await import(pathToFileURL(resolve(core, "🟦️.ts")));
const fixture = file => JSON.parse(readFileSync(resolve(core, "🧪️tests/🧫️fixtures", file), "utf8"));
const { overlay } = fixture("🔣️.json");
const sql = new Database(":memory:");
const decision = sql.query(`select case when ?1 is not ?3 and ?1 is not ?2 then ?1 end as committed`);
for (const row of fixture("handoff-retirement.json")) {
  const life = new TextOverlaySession();
  life.sync({ ...overlay, id:row.published });
  const emitted = life.sync(row.next === null ? null : { ...overlay, id:row.next }, row.handoff ?? undefined);
  const { committed } = decision.get(row.published, row.handoff, row.next);
  assert.deepEqual(committed === null ? [] : [committed], row.commits, row.name);
  assert.deepEqual(emitted.map(event => [event.action,event.id]), row.commits.map(id => [overlay.actions.commit,id]), row.name);
  assert.equal(life.overlay?.id ?? null, row.open, row.name);
}
sql.close();
console.log("Shared handoff retirement fixture and SQLite reference passed");
