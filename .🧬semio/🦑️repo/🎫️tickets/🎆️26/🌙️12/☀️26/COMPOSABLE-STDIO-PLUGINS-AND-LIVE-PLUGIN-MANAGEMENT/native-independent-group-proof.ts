import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {Graph,alg} from "graphlib";
import {Database} from "bun:sqlite";
import Parser from "web-tree-sitter";
const dir="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/";
const cases=JSON.parse(await readFile(dir+"🧪️native-leaf.json","utf8"));
const db=new Database(":memory:");db.exec("create table candidate(id text,dep text);create table resident(id text,dep text);create table blocked(id text)");
for(const row of cases){db.exec("delete from candidate;delete from resident;delete from blocked");const graph=new Graph();
 for(const id of [...row.selected,...row.blocked])graph.setNode(id);
 for(const [id,deps] of [...row.candidate,...row.resident]){graph.setNode(id);for(const dep of deps)graph.setEdge(id,dep)}
 for(const [table,edges] of [["candidate",row.candidate],["resident",row.resident]] as const)for(const [id,deps] of edges){if(!deps.length)db.run('insert into '+table+' values (?,null)',[id]);else for(const dep of deps)db.run('insert into '+table+' values (?,?)',[id,dep])}
 for(const id of row.blocked)db.run("insert into blocked values (?)",[id]);
 const reverse=new Graph();for(const id of graph.nodes())reverse.setNode(id);for(const edge of graph.edges())reverse.setEdge(edge.w,edge.v);
 const selected=new Set<string>(row.selected),deferred=new Set<string>();
 for(const id of alg.preorder(graph,row.blocked))if(selected.has(id))deferred.add(id);
 let changed=true;while(changed){changed=false;for(const id of [...deferred]){for(const other of [...alg.preorder(graph,[id]),...alg.preorder(reverse,[id])])if(selected.has(other)&&!deferred.has(other)){deferred.add(other);changed=true}}}
 const eligible=db.query("select exists(select 1 from candidate where id=?1) and not exists(select 1 from candidate where id=?1 and dep is not null) and not exists(select 1 from resident where dep=?1) and not exists(select 1 from blocked where id=?1) as eligible");
 for(const id of [...deferred])if((eligible.get(id) as {eligible:number}).eligible)deferred.delete(id);
 assert.deepEqual([...selected].filter(id=>!deferred.has(id)).sort(),row.safe,row.name);assert.deepEqual([...deferred].sort(),row.deferred,row.name);
}
db.close();const src=await readFile(dir+"🦀️.rs","utf8");assert(src.includes("fn native_include_independent_reload("));assert(src.includes("native_include_independent_reload(&candidate_graph"));const native=src.slice(src.indexOf("async fn apply_native_plugin_group("),src.indexOf("async fn apply_native_plugin_selection"));assert(native.includes("self.plan_group_reload(&ids, catalog)"));assert(native.includes("self.apply_native_plugin_selection(target, ids"));const apply=src.slice(src.indexOf("async fn apply_native_plugin_selection"),src.indexOf("/// 📥️ Starts cancellable receipt"));assert(apply.includes("self.preflight_plugin_retirement(&ids)?"));assert(apply.includes("semio_framework::manifest::resolve_load_order"));
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));const tree=parser.parse(src);assert(tree&&!tree.rootNode.hasError());console.log("passed nine native group cases against Graphlib and SQLite; Rust source integration parses");
