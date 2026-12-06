import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { mcpComponentModelClosureV1 } from "../🟦️.ts";
import corpus from "./🔣️.json";

for (const row of corpus.rows) {
  test(`component model closure: ${row.name}`, () => {
    expect(mcpComponentModelClosureV1(corpus.registry, row.pluginId).map(entry => entry.pluginId)).toEqual(row.closure);
  });
}

test("component model closure agrees with an independent recursive SQLite query", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table plugin(id text primary key, ord integer, extends text, consumes text, contributes text, deps text)");
    corpus.registry.forEach((entry, ord) => db.run("insert into plugin values (?,?,?,?,?,?)", [entry.pluginId, ord, entry.extends ?? null, JSON.stringify(entry.consumes), JSON.stringify(entry.contributes), JSON.stringify(entry.dependsOn)]));
    for (const row of corpus.rows) {
      if (!corpus.registry.some(entry => entry.pluginId === row.pluginId)) continue;
      const ids = db.query(`with recursive host(id) as (select ?1 union select value from host, plugin p, json_each(p.deps) where p.id = host.id),
        consumed(cap) as (select distinct c.value from host, plugin p, json_each(p.consumes) c where p.id = host.id)
        select id from (select id, -1 ord from plugin where id = ?1 union all select p.id, p.ord from plugin p where p.id <> ?1 and p.extends in (select id from host) and exists (select 1 from json_each(p.contributes) k where k.value in (select cap from consumed))) order by ord`).all(row.pluginId).map(found => (found as { id: string }).id);
      expect(ids).toEqual(row.closure);
    }
  } finally { db.close(); }
});
