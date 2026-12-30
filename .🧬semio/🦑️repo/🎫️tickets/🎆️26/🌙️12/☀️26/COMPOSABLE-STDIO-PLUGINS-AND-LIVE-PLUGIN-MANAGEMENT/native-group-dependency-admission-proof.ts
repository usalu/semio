import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
const module = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs";
const cases = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🧪️native-deps.json").json();
const db = new Database(":memory:");
try {
  const oracle = db.query(`
    with recursive
    available(id) as (select value ->> '$[0]' from json_each(?1)),
    directed(owner, dependency) as (select row.value ->> '$[0]', child.value
      from json_each(?1) row, json_each(row.value -> '$[1]') child),
    affected(owner, dependency) as (select * from directed union select row.value ->> '$[0]', child.value
      from json_each(?2) row, json_each(row.value -> '$[1]') child),
    selected(id, ord) as (select value, key from json_each(?3)),
    walk(root, id, path, cycle) as (
      select id, id, json_array(id), false from selected union all
      select walk.root, edge.dependency, json_insert(walk.path, '$[#]', edge.dependency),
        exists(select 1 from json_each(walk.path) where value = edge.dependency)
      from walk join directed edge on edge.owner = walk.id where not walk.cycle
    ),
    failed(id) as (select distinct root from walk where cycle or id not in available or id in (select value from json_each(?4))),
    directional(a, b, d) as (select owner, dependency, 0 from affected union select dependency, owner, 1 from affected),
    reachable(a, b, d) as (
      select a,b,d from directional union
      select walk.a, next.b, walk.d from reachable walk join directional next on walk.b = next.a and walk.d = next.d
    ),
    deferred(id) as (
      select id from failed union
      select related.b from deferred join reachable related on related.a = deferred.id where related.b in (select id from selected)
    )
    select (select json_group_array(id) from (select selected.id from selected join failed using(id) order by ord)) as failed,
      (select json_group_array(id) from (select id from selected where id not in deferred order by ord)) as admitted
  `);
  for (const row of cases) {
    const actual = oracle.get(...[row.available,row.resident,row.selected,row.versionInvalid].map(value=>JSON.stringify(value)));
    assert.deepEqual(JSON.parse(actual.failed),row.failed,row.name);
    assert.deepEqual(JSON.parse(actual.admitted),row.admitted,row.name);
  }
  const source = await Bun.file(module).text();
  const admission = source.slice(source.indexOf("async fn apply_native_plugin_selection"),source.indexOf("    pub fn begin_native_generation"));
  assert.match(admission, /native_group_dependency_failures\s*\(/u, "The native command must test each selected branch after a combined dependency rejection");
  assert.match(admission, /native_group_safe_ids\s*\(/u, "Independent selected branches must reach native publication planning");
  console.log("Native dependency-admission cases match SQLite and the production grouped path");
} finally {db.close();}
