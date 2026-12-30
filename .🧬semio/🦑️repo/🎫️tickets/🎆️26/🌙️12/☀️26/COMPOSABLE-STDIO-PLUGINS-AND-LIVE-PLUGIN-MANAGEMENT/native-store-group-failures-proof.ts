import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🧪️native-store-failures.json";
const db = new Database(":memory:");
db.exec("CREATE TABLE edge(owner TEXT, dependency TEXT)");
const insert = db.prepare("INSERT INTO edge VALUES (?,?)");
const walk = db.query(`WITH RECURSIVE reach(id) AS (SELECT ?1 UNION SELECT CASE WHEN ?2 THEN edge.dependency ELSE edge.owner END FROM edge JOIN reach ON CASE WHEN ?2 THEN edge.owner ELSE edge.dependency END=reach.id) SELECT id FROM reach`);
for (const row of cases) {
  db.exec("DELETE FROM edge");
  for (const [owner, dependencies] of row.edges as [string,string[]][]) for (const dependency of dependencies) insert.run(owner,dependency);
  const selected=new Set([...row.selected,...row.failed]);
  const reachable=(id:string,direction:number)=>(walk.all(id,direction) as {id:string}[]).map(row=>row.id);
  const held=new Set<string>();
  for(const id of row.failed) for(const related of reachable(id,1)) if(selected.has(related)) held.add(related);
  const pending=[...held];
  while(pending.length) { const id=pending.pop()!; for(const direction of [0,1]) for(const related of reachable(id,direction)) if(selected.has(related)&&!held.has(related)){held.add(related);pending.push(related)} }
  assert.deepEqual(row.selected.filter(id=>!held.has(id)),row.safe,row.name);
}
db.close();
const workspace=new URL("../../../../../../../",import.meta.url);
const base=new URL("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/",workspace);
const actions=await readFile(new URL("🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",base),"utf8");
const state=await readFile(new URL("🧲️plugins/🧬️component/🦀️.rs",base),"utf8");
for(const marker of ["native_group_safe_ids(&ids, &failures, &edges)","candidate.record() == record","native_store_roster_matches(&store_catalog.records, publication.current_records())","store_catalog.failures.iter()","try_pin_current_native_extensions(&store_root, &worker_prepared)"]) assert(actions.includes(marker),marker);
assert(state.includes("pub records: Vec<semio_renderer_wgpu_program_bridge::NativeExtensionRecord>"));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm",workspace))));
for(const source of [actions,state]) assert(!parser.parse(source)?.rootNode.hasError(),"Rust syntax");
console.log("PASS native failure cases against SQLite; full-roster source custody and Rust syntax");
