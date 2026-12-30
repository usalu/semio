import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {resolveMountedSelectionV1,mountedAuthoredOwnerIdsV1} from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/📋️index/selection.ts";
import roster from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json" with {type:"json"};
import spatial from "./plugin-3d-group.json" with {type:"json"};
const expectedOwners = [...new Set([...roster.owners.map(row=>row.id),...spatial.owners.map(row=>row.id),"animate"])].sort();
assert.deepEqual(mountedAuthoredOwnerIdsV1(),expectedOwners);
const graph:Record<string,string[]>={a:["base"],b:["a","extra"],base:[],extra:[]};const ids=resolveMountedSelectionV1(["b","a"],id=>{assert(id in graph);return graph[id]!});
const db=new Database(":memory:");db.run("create table edge(owner text,dependency text)");for(const [id,deps] of Object.entries(graph))for(const d of deps)db.run("insert into edge values (?,?)",[id,d]);const oracle=db.query("with recursive closure(id) as (values ('b'),('a') union select dependency from edge join closure on owner=closure.id) select id from closure order by id").all().map((r:any)=>r.id);assert.deepEqual([...ids].sort(),oracle);for(const [id,deps] of Object.entries(graph))for(const dep of deps)assert(ids.indexOf(dep)<ids.indexOf(id));assert.throws(()=>resolveMountedSelectionV1(["a"],()=>["a"]),/cycle/i);assert.equal(mountedAuthoredOwnerIdsV1().length,26);db.close();console.log("PASS full selection closure and order against SQLite");
