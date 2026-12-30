import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const site = resolve(process.argv[2] ?? "/Users/ueli/Documents/jack.semio-tech.com");
const expectedSite = process.argv[3] ?? "605681ad7aeaa06e";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const receipt = await readFile(join(site,"semio-site.json"));
const manifest = JSON.parse(receipt.toString("utf8"));
assert.equal(manifest.site,expectedSite);
const load = async (path: string) => {
 const bytes=await readFile(join(site,path)), row=manifest.files.find((r:{path:string})=>r.path===path);
 assert(row,path);
 assert.equal(bytes.length,row.bytes,path);
 assert.equal(sha(bytes),row.sha256,path);
 return bytes;
};
const files = ["try/app.js","try/trinity_jack_lsp.js","try/trinity_jack_lsp_bg.wasm"];
const [, , wasm] = await Promise.all(files.map(load));
const artifact = (path: string) => pathToFileURL(join(site,"try",path)).href;
const { initSync, JackLspSession } = await import(artifact("trinity_jack_lsp.js"));
const { plainPreviewValue } = await import(artifact("app.js"));
initSync({module:wasm});
const session = new JackLspSession();
let id=0;
const send = (method: string, params: object) => JSON.parse(session.handleMessageJson(JSON.stringify({jsonrpc:"2.0",id:++id,method,params})))[0];
const query = (source: string, parameters?:object) => send("jack/runQuery",{source,locale:"en",parameters});
const fixtureRoot = "🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🧪️tests/🧫️fixtures/🎓️acceptance";
const fixturePaths=["🕸️graphs","✍️writes","👁️preview","🧬️merge"].map(area=>join(fixtureRoot,area,"🔣️.json"));
const fixtureBytes=await Promise.all(fixturePaths.map(path=>readFile(path)));
const [graphData,...caseData]=fixtureBytes.map(bytes=>JSON.parse(bytes.toString("utf8")));
const graphs=graphData.graphs;
const cases=caseData.flatMap(area=>area.cases);
assert.equal(new Set(cases.map(entry=>entry.id)).size,cases.length);

const endpoint = (id: string, port?:string) => port ? id+"@"+port : id;
const graphRows = (graph:any) => [
 ...graph.nodes.map(({id,kind,properties}:any)=>({type:"node",id,kind,properties})),
 ...graph.edges.map(({id,kind,source,target,sourcePort,targetPort,properties}:any)=>({
  type:"edge",id,kind,source:endpoint(source,sourcePort),target:endpoint(target,targetPort),properties,
 })),
];
const order = (rows:any[]) => rows.sort((a,b)=>a.type.localeCompare(b.type)||a.id.localeCompare(b.id));
const view = () => {
 const response = query("MATCH (n) RETURN n ORDER BY id(n); MATCH ()-[r]->() RETURN r ORDER BY id(r)");
 assert(!response.error,JSON.stringify(response.error));
 assert.equal(response.result.results.length,2);
 assert(response.result.results.every((table:any)=>!table.truncated));
 return response.result.results.map((table:any)=>table.rows);
};

const db = new Database(":memory:");
db.exec("create table entities(type text,id text,body text,primary key(type,id)) strict");
const add = db.query("insert into entities values (?1,?2,?3)");
const read = db.query("select body from entities where type=?1 and id=?2");
const edit = db.query("update entities set body=?3 where type=?1 and id=?2");
const remove = db.query("delete from entities where type=?1 and id=?2");
const all = db.query("select body from entities");
const failures: {id:string;error:string}[]=[];
let checkedEffects=0, checkedProjectedGraphs=0, checkedPersistence=0;

function apply(changes:any[], initial:any[]) {
 db.exec("delete from entities");
 for(const row of graphRows(initial))add.run(row.type,row.id,JSON.stringify(row));
 const ids=new Map<string,string>();
 const alias=(id:string)=>ids.get(id)??id;
 const effects=[];
 for(const change of changes){
  const {kind,key,entity,after,before}=change;
  const {type,id}=entity;
  assert(["node","edge"].includes(type));
  if(kind==="created"){
   assert.equal(before,null);
   assert(!ids.has(id));
   ids.set(id,"$new"+(ids.size+1));
   const properties=plainPreviewValue(after);
   const name=alias(id);
   const withEndpoints=type==="node"?{}:{source:endpoint(entity.source,entity.sourcePort),target:endpoint(entity.target,entity.targetPort)};
   const row={type,id:name,kind:key,properties,...withEndpoints};
   for(const side of ["source","target"] as const)if(side in row){
    const value=row[side] as string,port=value.indexOf("@");
    row[side]=port<0?alias(value):alias(value.slice(0,port))+value.slice(port);
   }
   add.run(type,name,JSON.stringify(row));
   effects.push({op:type==="node"?"createNode":"createEdge",id:name,kind:key,properties,...(type==="edge"?{source:row.source,target:row.target}:{})});
   continue;
  }
  const fixtureId=alias(id), stored=read.get(type,fixtureId) as {body:string}|null;
  assert(stored,"Missing change target "+type+":"+fixtureId);
  const row=JSON.parse(stored.body);
  const marker=type==="node"?{$node:fixtureId}:{$edge:fixtureId};
  if(kind==="deleted"){
   assert.equal(after,null);
   remove.run(type,fixtureId);
   effects.push({op:"delete",entity:marker});
  }else{
   assert.deepEqual(plainPreviewValue(before),row.properties[key]??null,"change before");
   if(kind==="propertySet"){
    const value=plainPreviewValue(after);
    row.properties[key]=value;
    effects.push({op:"set",entity:marker,key,value});
   }else{
    assert.equal(kind,"propertyRemoved");
    assert.equal(after,null);
    delete row.properties[key];
    effects.push({op:"remove",entity:marker,key});
   }
   edit.run(type,fixtureId,JSON.stringify(row));
  }
 }
 return {effects,alias,rows:order((all.all() as {body:string}[]).map(row=>JSON.parse(row.body)))};
}

function normalizeValue(value:any,alias:(id:string)=>string):any{
 if(Array.isArray(value))return value.map(item=>normalizeValue(item,alias));
 if(value&&typeof value==="object"){
  if(value.type==="node")return {$node:alias(value.id)};
  if(value.type==="edge")return {$edge:alias(value.id)};
  if(value.type==="path")return {$path:value.items.map((item:any)=>alias(item.id))};
  return Object.fromEntries(Object.entries(value).map(([key,item])=>[key,normalizeValue(item,alias)]));
 }
 return value;
}

try{
 assert(send("initialize",{locale:"en",capabilities:{}}).result);
 for(const entry of cases){
  try{
   assert.equal(entry.limits,undefined);
   const graph=graphs[entry.graph], expectation=entry.expect;
   assert(graph);
   const snapshot={nodes:graph.nodes.map((node:any)=>({...node,name:node.label})),edges:graph.edges.map((edge:any)=>({
    ...edge,source:endpoint(edge.source,edge.sourcePort),target:endpoint(edge.target,edge.targetPort),
   }))};
   assert.equal(send("jack/loadSnapshot",{json:JSON.stringify(snapshot)}).result,null);
   const initial=view();
   const response=query(entry.query,entry.parameters);
   assert.deepEqual(view(),initial,"preview persisted staged changes or damaged the snapshot");
   checkedPersistence++;
   if(expectation.error){
    assert(response.error,"expected the query to fail");
    if(expectation.error.code!==undefined)assert.equal(response.error.data?.code,expectation.error.code);
    continue;
   }
   assert(!response.error,JSON.stringify(response.error));
   const result=response.result;
   assert(Array.isArray(result.changes));
   const {effects,alias,rows}=apply(result.changes,graph);
   if(expectation.effects!==undefined){
    const expected=expectation.effects.map((effect:any)=>effect.op==="createEdge"
     ? (({sourcePort,targetPort,...rest})=>({...rest,source:endpoint(rest.source,sourcePort),target:endpoint(rest.target,targetPort)}))(effect)
     :effect);
    assert.deepEqual(effects,expected,"change log");
    checkedEffects++;
   }
   if(expectation.graphAfter!==undefined){
    const projected=/^\s*(PREVIEW|EXPLAIN)\b/i.test(entry.query)?order(graphRows(graph)):rows;
    assert.deepEqual(projected,order(graphRows(expectation.graphAfter)),"projected effects");
    checkedProjectedGraphs++;
   }
   if(expectation.columns!==undefined){
    assert.equal(result.results.length,1);
    const table=result.results[0];
    assert.equal(table.truncated,false);
    assert.deepEqual(table.columns,expectation.columns);
    const actual=table.rows.map((row:any[])=>row.map((cell:any)=>normalizeValue(plainPreviewValue(cell),alias)));
    if(expectation.ordered)assert.deepEqual(actual,expectation.rows);
    else{
     for(const row of expectation.rows){
      const index=actual.findIndex((found:any)=>Bun.deepEquals(found,row,true));
      assert(index>=0,JSON.stringify({expected:row,actual}));
      actual.splice(index,1);
     }
     assert.deepEqual(actual,[]);
    }
   }
  }catch(error){failures.push({id:entry.id,error:String(error).slice(0,900)});}
 }
}finally{db.close();session.free();}
await Promise.all(files.map(load));
assert(receipt.equals(await readFile(join(site,"semio-site.json"))));
for(const [i,path] of fixturePaths.entries())assert(fixtureBytes[i].equals(await readFile(path)),path);
console.log(JSON.stringify({site:manifest.site,wasm:sha(wasm),fixtures:Object.fromEntries(fixturePaths.map((path,i)=>[path,sha(fixtureBytes[i])])),total:cases.length,passed:cases.length-failures.length,checkedEffects,checkedProjectedGraphs,checkedPersistence,failures},null,2));
process.exitCode=failures.length?1:0;
