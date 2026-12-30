"use strict";
const fs=require("node:fs"),vm=require("node:vm"),assert=require("node:assert/strict"),ts=require("typescript"),{DatabaseSync}=require("node:sqlite");
const input=JSON.parse(fs.readFileSync(__dirname+"/core-stage-timing-fixture.json","utf8"));
const validate=new (require("ajv"))().compile(JSON.parse(fs.readFileSync(__dirname+"/core-stage-timing-schema.json","utf8")));
assert.ok(validate(input),JSON.stringify(validate.errors));
assert.equal(validate({...input,cases:[{...input.cases[0],expected:["bogus"]}]}),false);
const source=fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts","utf8");
const changes=[
 ["await openCache().catch", 'await timed("open", () => openCache()).catch'],
 ["await cache?.match(url).catch", 'await timed("match", () => cache?.match(url)).catch'],
 ["await compile(cached)", 'await timed("compile", () => compile(cached))'],
 ["await fetchCore(url, { cache: cached ? \"reload\" : revisioned ? \"force-cache\" : \"default\" })", 'await timed("fetch", () => fetchCore(url, { cache: cached ? "reload" : revisioned ? "force-cache" : "default" }))'],
 ["await compile(response)", 'await timed("compile", () => compile(response))'],
 ["await cache.put(url, copy)", 'await timed("put", () => cache.put(url, copy))'],
 ["await cache.keys()", 'await timed("keys", () => cache.keys())'],
 ["await Promise.all([...obsolete, ...current.slice(0, -4).filter(key => key.url !== url)].map(key => cache.delete(key)))", 'await timed("prune", () => Promise.all([...obsolete, ...current.slice(0, -4).filter(key => key.url !== url)].map(key => cache.delete(key))))']
];
let modified=source;
for(const [before,after] of changes){assert.equal(modified.split(before).length,2,"source drift: "+before);modified=modified.replace(before,after)}
function compile(text,context){let js=ts.transpileModule(text,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;context.exports={};vm.runInNewContext(js,context);return context.exports.compileShardCore}
async function run(c,instrumented){
 let time=0, events=[], rows=[], error=new Error("fixture-failure"), token={module:true};
 const op=(name,result)=>{events.push(name);time+=input.durationMs[name];if(c.fail===name)throw error;return result};
 const response={ok:true,status:200,body:{cancel:()=>Promise.resolve()},headers:{get:()=> "123"},clone(){return this}};
 const cache={match:async()=>op("match",c.cached?response:undefined),put:async()=>op("put"),keys:async()=>op("keys",[{url:"https://example.test/one.wasm?h=ffffffffffffffffffffffffffffffff"}]),delete:async()=>op("prune",true)};
 const context={URL,WebAssembly:{compileStreaming:async()=>op("compile",token)},timed:async(name,fn)=>{let start=time,outcome="ok";try{return await fn()}catch(e){outcome="error";throw e}finally{rows.push({name,ms:time-start,outcome})}}};
 const f=compile(instrumented?modified:source,context);let result, thrown;
 try {result=await f("https://example.test/one.wasm?h=0123456789abcdef0123456789abcdef","https://example.test",async()=>op("fetch",response),async()=>op("open",cache))}catch(e){thrown=e}
 return {events,rows,result,thrown,error,token};
}
(async()=>{
 const db=new DatabaseSync(":memory:");db.exec("create table timing(case_id text, stage text, millis integer, outcome text)");
 for(const c of input.cases){let base=await run(c,false), measured=await run(c,true);assert.deepEqual(measured.events,base.events,c.id+" calls");assert.equal(Boolean(measured.thrown),Boolean(base.thrown),c.id+" rejection");assert.equal(measured.thrown===measured.error,base.thrown===base.error,c.id+" error identity");assert.equal(measured.result===measured.token,base.result===base.token,c.id+" result identity");
  assert.deepEqual(measured.rows.map(x=>x.name),c.expected,c.id+" stages");
  for(const row of measured.rows)db.prepare("insert into timing values(?,?,?,?)").run(c.id,row.name,row.ms,row.outcome);
  const sum=db.prepare("select sum(millis) as total from timing where case_id=?").get(c.id).total;
  assert.equal(sum,c.expected.reduce((a,k)=>a+input.durationMs[k],0),c.id+" sqlite oracle");
 }
 console.log("four actual-loader mock controls passed; SQLite independent duration oracle passed");
})().catch(e=>{console.error(e);process.exitCode=1});
