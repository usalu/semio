import assert from "node:assert/strict";
import {chmodSync,copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";
import {CallToolResultSchema} from "@modelcontextprotocol/sdk/types.js";

const [rust, go, root, scratch, python, rustRunner, statusCheck] = process.argv.slice(2);
const place=mkdtempSync(join(scratch,"fm-"));
const modules=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const mcp=join(modules,"🔌️mcp");
const fixture=JSON.parse(readFileSync(join(mcp,"🧪️tests/🧫️fixtures/🏗️build-surface.json"),"utf8"));
const fleetStatusPolicy=JSON.parse(readFileSync(join(modules,"📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json"),"utf8")).definitions.Policy.const;
const expected=fixture.tools.filter(name=>name.startsWith("fleet_run_"));
const vectors=fixture.vectors.filter(row=>row.tool.startsWith("fleet_run_"));
const names=["rust","go"].filter(name=>(name==="rust"?rust:go)!=="-");
const report=new Map();
const stub=`#!${python}
import os,sys,json,time,signal
from pathlib import Path
w=sys.argv[1:]; trace=Path(os.environ['PROOF_TRACE']);
if w[:2]==['session','open']:
 print(json.dumps({'address':'0123456789ab.sfixture','session':{'id':'sfixture','agent':{'id':'fixture'},'resources':{'cargo':{'lane':'lfixture'}}}})); sys.exit(0)
if w[:2]==['fleet','status']:
 print(json.dumps({'argv':w})); sys.exit(0)
if w[:2]!=['fleet','run'] or os.environ.get('SEMIO_FLEET_RUN_WIRE')!='1': sys.exit(21)
with (trace/'arguments').open('a') as f: print(json.dumps(w),file=f)
if '--on=cancel' in w:
 def stop(*_):
  (trace/'stopped').write_text('stop'); sys.exit(2)
 signal.signal(signal.SIGTERM,stop); signal.signal(signal.SIGINT,stop)
 (trace/'started').write_text('start'); time.sleep(120); sys.exit(31)
if '--on=unavailable' in w:
 print(json.dumps({'version':1,'kind':'fault','operation':'leases status','fault':{'code':'unavailable','en':'No admitted worker','de':'Kein zugelassener Worker'}})); sys.exit(2)
print('worker accepted; 1 of 1',file=sys.stderr,flush=True)
print(json.dumps({'version':1,'kind':'done','operation':'fixture','worker':'fixture','argv':w}));
`;
const wait=async(path)=>{
 const end=Date.now()+10000;
 while(!existsSync(path)&&Date.now()<end)await new Promise(resolve=>setTimeout(resolve,35));
 assert.ok(existsSync(path),`missing ${path}`);
};
const ajv=new Ajv({strict:false});
const checkStatus=tool=>{
 assert.equal(tool.annotations.readOnlyHint,true);
 assert.deepEqual(Object.keys(tool.inputSchema.properties).sort(),["agent","detail","language","limit","origin","section","tool","workers"]);
 assert.deepEqual(tool.inputSchema.properties.section.enum,fleetStatusPolicy.summary.sections);
 assert.equal(tool.inputSchema.properties.limit.maximum,fleetStatusPolicy.runs.maximumRows);
 for(const row of fixture.vectors.filter(row=>row.tool==="fleet_status"))assert.equal(ajv.compile(tool.inputSchema)(row.arguments),row.valid,row.id);
};
try {
 for(const name of names) {
  const local=join(place,name),home=join(local,"home"),work=join(local,"work");
  mkdirSync(home,{recursive:true});mkdirSync(work);
  writeFileSync(join(work,"package.json"),'{"name":"fixture","workspaces":[]}');
  writeFileSync(join(work,"📋️project.json"),'{"name":"fixture"}');
  const repos=[join(local,"repo"),join(local,"repo-build")];
  const executable=repos[name==="rust"?0:1], backend=repos[name==="rust"?1:0];
  copyFileSync(name==="rust"?rust:go,executable);writeFileSync(backend,stub);chmodSync(backend,0o755);
  const scoped=name==="rust"?work:root;
  const env={HOME:home,USERPROFILE:home,PATH:process.env.PATH??"",SEMIO_LANGUAGE:"en",PROOF_TRACE:local};
  const transport=(command,args)=>new StdioClientTransport({command,args,cwd:scoped,stderr:"pipe",env});
  if(name==="rust"&&rustRunner) {
   const publicClient=new Client({name:"fleet-production-discovery",version:"1.0.0"});
   await publicClient.connect(transport(executable,["mcp","--repo",scoped]));
   try {
    const listed=[];let cursor;
    do {const page=await publicClient.listTools({cursor});listed.push(...page.tools);cursor=page.nextCursor;}while(cursor);
    assert.deepEqual(listed.filter(tool=>tool.name.startsWith("fleet_run_")).map(tool=>tool.name).sort(),expected);
    if(statusCheck)checkStatus(listed.find(tool=>tool.name==="fleet_status"));
   } finally {await publicClient.close();}
  }
  const client=new Client({name:`fleet-sdk-${name}`,version:"1.0.0"});
  await client.connect(name==="rust"&&rustRunner?transport(rustRunner,[backend,scoped]):transport(executable,["mcp","--repo",scoped]));
  try {
   const tools=[];let cursor;
   do { const page=await client.listTools({cursor});tools.push(...page.tools);cursor=page.nextCursor; } while(cursor);
   const indexed=new Map(tools.filter(tool=>tool.name.startsWith("fleet_run_")).map(tool=>[tool.name,tool]));
   assert.deepEqual([...indexed.keys()].sort(),expected);
   for(const [id,tool] of indexed) {
    assert.equal(tool.annotations.openWorldHint,true,id);
    assert.equal(tool.execution.taskSupport,"optional",id);
    assert.equal(tool.inputSchema.additionalProperties,false,id);
    assert.equal(Object.hasOwn(tool.inputSchema.properties,"argv"),false,id);
   }
   assert.equal(indexed.get("fleet_run_cache_gc_plan").annotations.readOnlyHint,true);
   assert.equal(indexed.get("fleet_run_graph").annotations.readOnlyHint,false);
   for(const row of vectors)assert.equal(ajv.compile(indexed.get(row.tool).inputSchema)(row.arguments),row.valid,row.id);
   const resource=await client.readResource({uri:"repo://build-surface"});
   const manifest=JSON.parse(resource.contents[0].text);
   assert.ok(manifest.remoteExcluded["fleet clean"].en);
   assert.equal(manifest.tools.filter(row=>row.remoteOperation).length,expected.length);
   const row=vectors.find(row=>row.valid&&row.tool==="fleet_run_test_file");
   const steps=[];
   const got=await client.callTool({name:row.tool,arguments:row.arguments},CallToolResultSchema,{timeout:20000,onprogress:event=>steps.push(event.progress)});
   assert.equal(got.isError??false,false,`${name} ${JSON.stringify(got)}`);
   assert.deepEqual(got.structuredContent.data.argv,row.argv);
   const literal=vectors.find(candidate=>candidate.id==="fleet path cannot replace a named worker");
   assert.ok(literal?.valid);
   const held=await client.callTool({name:literal.tool,arguments:literal.arguments},CallToolResultSchema,{timeout:20000});
   assert.equal(held.isError??false,false,`${name} ${JSON.stringify(held)}`);
   assert.deepEqual(held.structuredContent.data.argv,literal.argv);
   assert.ok(steps.length>=1);
   const refused=await client.callTool({name:"fleet_run_doctor",arguments:{worker:"fixture",fix:true}});
   assert.equal(refused.isError,true);
   const fault=await client.callTool({name:"fleet_run_leases_status",arguments:{worker:"unavailable"}});
   assert.equal(fault.isError,true);
   assert.equal(fault.structuredContent.data.fault.code,"unavailable");
   assert.equal(fault.structuredContent.exitCode,2);
   const controller=new AbortController();
   const cancelled=client.callTool({name:"fleet_run_leases_status",arguments:{worker:"cancel"}},CallToolResultSchema,{timeout:20000,signal:controller.signal});
   const reject=assert.rejects(cancelled);
   await wait(join(local,"started"));controller.abort();await reject;await wait(join(local,"stopped"));
   const after=await client.listTools({});assert.ok(after.tools.length>0);
   const schemas=Object.fromEntries([...indexed].map(([id,t])=>[id,{inputSchema:t.inputSchema,annotations:t.annotations,execution:t.execution}]));
   if(statusCheck) {
    const status=tools.find(tool=>tool.name==="fleet_status");checkStatus(status);
    const positive=fixture.vectors.find(row=>row.tool==="fleet_status"&&row.valid&&Object.hasOwn(row.arguments,"limit"));
    const got=await client.callTool({name:status.name,arguments:positive.arguments});
    assert.deepEqual(got.structuredContent.data.argv,positive.argv);
    assert.equal((await client.callTool({name:status.name,arguments:{seconds:60}})).isError,true);
    schemas.fleet_status={inputSchema:status.inputSchema,annotations:status.annotations,execution:status.execution};
   }
   report.set(name,schemas);
  } finally { await client.close(); }
 }
 if(names.length===2)assert.deepEqual(report.get("rust"),report.get("go"));
 if(statusCheck)console.log("Fleet status schema, exact read flags and sibling refusal agreed between Rust and Go");
 console.log(`${expected.length} typed fleet routes verified via ${names.join(" and ")} official SDK sessions, with ${vectors.length} schemas, typed outcomes, progress and cancellation`);
} finally { rmSync(place,{force:true,recursive:true}); }
