import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs").text();
const rows = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/hub-marketplace-cases.json").json() as {id:string;key:string}[];
const template = /id: format!\("(framework\.marketplace\.hub[^"]*)", plugin\.plugin_id\)/u.exec(source)?.[1]
  ?? /fn hub_marketplace_plugin_key\([^)]*\) -> String \{\s*format!\("(framework\.marketplace\.hub[^"]*)"/u.exec(source)?.[1];
assert(template, "The Hub row key must be derived from its literal production namespace");
const fixed = [...source.matchAll(/id: "(framework\.marketplace\.hub(?:\.groups|\.actions|\.refresh)?)"\.into\(\)/gu)].map(match=>match[1]!);
assert(fixed.includes("framework.marketplace.hub.actions"));
assert(source.includes('let id = "framework.marketplace.hub.groups";'));
fixed.push("framework.marketplace.hub.groups");
const identities = rows.map(row => template.replace("{}",row.id)).concat(fixed);
using db = new Database(":memory:");
const stats = db.query("SELECT COUNT(*) AS rows, COUNT(DISTINCT value) AS distinctRows FROM json_each(?1)");
assert.deepEqual(stats.get(JSON.stringify(identities)), {rows:identities.length,distinctRows:identities.length});
for(const row of rows) assert.equal(template.replace("{}",row.id),row.key);
assert(source.includes('action_args_json!({ "pluginId": plugin_id, "hubAdmission": admission })'));
console.log("WGPU Hub row keys, section keys, refresh key, and scoped targets matched");
