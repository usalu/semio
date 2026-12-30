import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import cases from "./marketplace-group-window.cases.json" with { type: "json" };

const root = new URL("../../../../../../../", import.meta.url);
const source = await Bun.file(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs", root)).text();
const local = source.slice(source.indexOf("let group_metadata ="), source.indexOf("sections.extend(missing_hosts"));
assert.match(local, /let id = "framework.marketplace.groups";[\s\S]*?tree_windows\.window_of\(FRAMEWORK_MARKETPLACE_TAB_ID, &group_key\)/u);
assert.match(local, /offset as usize\)\.min\(tags.len\(\) - 1\)[\s\S]*?total: tags.len\(\) as u32[\s\S]*?tags.into_iter\(\).skip\(offset\).take\(\(rows as usize\).min\(MARKETPLACE_WINDOW_NODE_BUDGET\)\)/u);
assert.match(local, /items: groups, window: Some\(window\)/u);

const db = new Database(":memory:");
try {
  const project = db.query(`with recursive
    member as (select 0 id where ?1 > 0 union all select id+1 from member where id+1 < ?1),
    visible as (select id from member order by id limit min(?3, ?4) offset max(0, min(?2, ?1-1)))
    select max(0,min(?2,?1-1)) as offset, count(*) as rows, min(id) as first, max(id) as last from visible`);
  for (const row of cases) assert.deepEqual(project.get(row.total, row.offset, row.viewport, row.budget),
    { offset: row.expectedOffset, rows: row.expectedRows, first: row.first, last: row.last });
} finally {
  db.close();
}
console.log("Marketplace group viewport and boundary cases matched SQLite and the local tree projection");
