import {expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetMeshCliV1} from "../⌨️command/🟦️.ts";
import {meshArgumentsV1,meshCallRefusalV1,meshInputRefusalV1,meshLaunchV1,meshProbeV1,meshReachRowsV1,meshTextV1,type MeshRunV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import mesh from "../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};

const never=new AbortController().signal;
const fake=(directory:string)=>{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"mesh.sh"),"");writeFileSync(join(directory,"mesh.cmd"),"");writeFileSync(join(directory,"origin.json"),"{}");};
const environment=(directory:string)=>({SEMIO_FLEET_MESH_DIR:directory,SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv);

test("every argument case is read or refused as the language-agnostic fixture says",()=>{
 for(const row of cases.arguments){
  if(row.refused)expect(()=>meshArgumentsV1(row.args),row.id).toThrow();
  else expect(meshArgumentsV1(row.args),row.id).toEqual(row.parsed as never);
 }
});

test("every verb case is accepted or refused against the verb set of the mesh schema before anything spawns",()=>{
 for(const row of cases.calls){
  const refusal=meshCallRefusalV1(row.origin,row.verb,row.args);
  expect(refusal?.key,row.id).toBe(row.refusal??undefined);
  if("reason" in row)expect(refusal?.values.reason,row.id).toBe(row.reason);
 }
 expect(Object.keys(mesh.definitions.Policy.const.verbs)).toEqual(cases.verbs);
 expect(cases.verbs).not.toContain("shell");
 const shell=meshCallRefusalV1("g1-m08","shell",["id"])!;
 expect(shell).toEqual({key:"refuse.verb",values:{verb:"shell",reason:"verb-unknown",list:cases.verbs.join(", ")}});
 expect(meshTextV1("en",shell.key,shell.values)).toBe(`\`shell\` is refused by the gate (verb-unknown); the verbs are: ${cases.verbs.join(", ")}. There is no shell verb, by design.`);
 expect(meshTextV1("de",shell.key,shell.values)).toBe(`\`shell\` wird vom Gate abgelehnt (verb-unknown); die Verben sind: ${cases.verbs.join(", ")}. Ein Shell-Verb gibt es absichtlich nicht.`);
});

test("every text has both languages and the same placeholders",()=>{
 for(const [key,row] of Object.entries(schema.definitions.Messages.const as Record<string,{en:string;de:string}>)){
  expect(row.en.length,key).toBeGreaterThan(0);expect(row.de.length,key).toBeGreaterThan(0);
  expect(row.en.match(/\{\w+\}/gu)?.sort(),key).toEqual(row.de.match(/\{\w+\}/gu)?.sort());
 }
 expect(meshTextV1("de","probe.progress",{done:1,total:2})).toBe("mesh probe: 1 von 2 Peers haben geantwortet");
});

test("the launch script is the one of the platform",()=>{
 expect(meshLaunchV1("/d","macos",["reach"])).toEqual({file:"/bin/sh",args:["/d/mesh.sh","reach"]});
 expect(meshLaunchV1("C:\\m","windows",["reach"],{ComSpec:"cmd.exe"}).args.slice(0,2)).toEqual(["/d","/c"]);
});

test("a machine without a provisioned mesh refuses in both languages without spawning",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-none-")),said:string[]=[];let spawned=0;
 try{
  const code=await runFleetMeshCliV1(["reach"],{SEMIO_FLEET_MESH_DIR:directory} as NodeJS.ProcessEnv,()=>{},{refuse:text=>said.push(text),run:async()=>{spawned++;return {status:0,stdout:"",stderr:""};}});
  expect(code).toBe(2);expect(spawned).toBe(0);
  expect(said.join("\n")).toContain("not provisioned");expect(said.join("\n")).toContain("nicht eingerichtet");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("call runs the verb through the launch script and exits with its status",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-call-")),lines:string[]=[],seen:string[][]=[];
 try{
  fake(directory);
  const run:MeshRunV1=async(_file,args)=>{seen.push([...args]);return {status:3,stdout:'{"ok":false,"status":3}\n',stderr:""};};
  expect(await runFleetMeshCliV1(["call","g1-m08","status","--json"],environment(directory),line=>lines.push(line),{run,platform:"macos"})).toBe(3);
  expect(seen[0]!.slice(1)).toEqual(["call","g1-m08","status"]);expect(lines).toEqual(['{"ok":false,"status":3,"target":"g1-m08"}']);
  const refused:string[]=[];
  expect(await runFleetMeshCliV1(["call","g1-m08","shell","id"],environment(directory),line=>lines.push(line),{run,platform:"macos",refuse:text=>refused.push(text)})).toBe(2);
  expect(seen.length).toBe(1);expect(refused.join("")).toContain("shell");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("reach prints the matrix as text and as one document",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-reach-")),lines:string[]=[];
 try{
  fake(directory);
  const run:MeshRunV1=async()=>({status:0,stdout:cases.reach.map(row=>JSON.stringify(row)).join("\n")+"\n",stderr:""});
  expect(await runFleetMeshCliV1(["reach","--json"],environment(directory),line=>lines.push(line),{run,platform:"linux"})).toBe(0);
  expect(JSON.parse(lines[0]!)).toEqual({version:1,rows:cases.reach});
  lines.length=0;
  expect(await runFleetMeshCliV1(["reach"],environment(directory),line=>lines.push(line),{run,platform:"linux"})).toBe(0);
  expect(lines.join("\n")).toContain("stale-entry");expect(lines.join("\n")).toContain("restart the mesh service");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("probe pings every probeable peer, falls back to status, skips parked peers and keeps the concurrency bound",async()=>{
 const rows=meshReachRowsV1(cases.reach.map(row=>JSON.stringify(row)).join("\n")),calls:string[]=[];let flight=0,peak=0;
 const result=await meshProbeV1(rows,async(origin,verb)=>{calls.push(`${origin} ${verb}`);flight++;peak=Math.max(peak,flight);await new Promise(done=>setTimeout(done,5));flight--;return {status:origin==="g1-m03"?1:origin==="g1-m05"&&verb==="ping"?1:0,stdout:"",stderr:""};},never);
 expect(Object.fromEntries(result.map(row=>[row.originId,row.verdict+(row.verb===undefined?"":":"+row.verb)]))).toEqual(cases.probe);
 expect(calls).not.toContain("g1-m02 ping");expect(peak).toBeLessThanOrEqual(schema.definitions.Policy.const.probe.concurrency);
});

test("a cancelled probe stops the queue and ends 130",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-cancel-")),controller=new AbortController(),lines:string[]=[];
 try{
  fake(directory);
  const run:MeshRunV1=async(_file,args)=>{if(args[1]==="reach")return {status:0,stdout:cases.reach.map(row=>JSON.stringify(row)).join("\n"),stderr:""};controller.abort();return {status:1,stdout:"",stderr:""};};
  expect(await runFleetMeshCliV1(["probe","--json"],environment(directory),line=>lines.push(line),{run,platform:"linux",signal:controller.signal,progress:()=>{}})).toBe(130);
  expect(JSON.parse(lines[0]!).cancelled).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("the real launch script path is spawned and its answer printed",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-real-")),lines:string[]=[];
 try{
  fake(directory);writeFileSync(join(directory,"mesh.sh"),'#!/bin/sh\necho "{\\"ok\\":true,\\"args\\":\\"$*\\"}"\nexit 0\n');chmodSync(join(directory,"mesh.sh"),0o755);
  expect(await runFleetMeshCliV1(["call","g1-m08","ping","--json"],environment(directory),line=>lines.push(line),{platform:"linux"})).toBe(0);
  expect(JSON.parse(lines[0]!)).toEqual({ok:true,args:"call g1-m08 ping",target:"g1-m08"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("collect and adopt wait as long as the gate works on them, every other verb keeps the call timeout, and the gate budget fits the wait",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-timeout-")),waits:Record<string,number>={};
 try{
  fake(directory);
  for(const verb of ["status","collect","adopt"]){
   const run:MeshRunV1=async(_file,_args,_signal,milliseconds)=>{waits[verb]=milliseconds/1000;return {status:0,stdout:'{"ok":true}\n',stderr:""};};
   await runFleetMeshCliV1(["call","g1-m08",verb,...verb==="adopt"?["0".repeat(64)]:[],"--json"],environment(directory),()=>{},{run,platform:"macos"});
  }
  expect(waits.status).toBe(120);
  const gate=JSON.parse(readFileSync(join(import.meta.dir,"..","..","..","..","..","🤝️shared-worktree","🔁️replica","🧷️sidecars","🕸️mesh","🧬️schema","🔣️.json"),"utf8")).definitions.Policy.const.disk.collectMilliseconds;
  expect(waits.collect*1000).toBeGreaterThan(gate);expect(waits.adopt).toBe(900);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("words after the separator are verb arguments, the way the MCP tool passes them",()=>{
 expect(meshArgumentsV1(["call","g1-m04","adopt","--json","--",`${"a".repeat(64)}`])).toEqual({action:"call",json:true,origin:"g1-m04",verb:"adopt",args:["a".repeat(64)]});
 expect(meshArgumentsV1(["call","g1-m04","rebaseline","--","--json"])).toMatchObject({json:false,args:["--json"]});
 expect(()=>meshArgumentsV1(["call","g1-m04","adopt","--x"])).toThrow();
});

test("every input case is accepted or refused against the input verbs of the mesh schema before anything spawns",()=>{
 for(const row of cases.inputs)expect(meshInputRefusalV1(row.verb,(row as {input?:string}).input)?.key,row.id).toBe(row.refusal??undefined);
 const taking=Object.entries(mesh.definitions.Policy.const.verbs).filter(([,rule])=>(rule as {input?:string}).input==="json").map(([name])=>name);
 expect(taking).toEqual(["listing","sweep-lost","read","lost"]);
 expect(meshInputRefusalV1("read",JSON.stringify({paths:["a".repeat(mesh.definitions.Policy.const.lost.maximumInputBytes)]}))?.key).toBe("refuse.inputSize");
});

test("call carries the request object of listing and read to the launch script as its whole stdin",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-input-")),bodies:(string|undefined)[]=[];
 try{
  fake(directory);
  const run:MeshRunV1=async(_file,_args,_signal,_timeout,input)=>{bodies.push(input);return {status:0,stdout:'{"ok":true}\n',stderr:""};};
  const body='{"paths":["Cargo.toml"]}';
  expect(await runFleetMeshCliV1(["call","g1-m03","read",`--input=${body}`,"--json"],environment(directory),()=>{},{run,platform:"macos"})).toBe(0);
  expect(await runFleetMeshCliV1(["call","g1-m03","listing","--input=-","--json"],environment(directory),()=>{},{run,platform:"macos",stdin:async()=>'{"dirs":[""]}'})).toBe(0);
  expect(await runFleetMeshCliV1(["call","g1-m03","status","--json"],environment(directory),()=>{},{run,platform:"macos"})).toBe(0);
  expect(bodies).toEqual([body,'{"dirs":[""]}',undefined]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("call refuses an input the verb cannot take in both languages without spawning",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-input-bad-")),said:string[]=[];let spawned=0;
 try{
  fake(directory);
  const run:MeshRunV1=async()=>{spawned++;return {status:0,stdout:"",stderr:""};};
  expect(await runFleetMeshCliV1(["call","g1-m03","status","--input={}"],{SEMIO_FLEET_MESH_DIR:directory} as NodeJS.ProcessEnv,()=>{},{run,platform:"macos",refuse:text=>said.push(text)})).toBe(2);
  expect(await runFleetMeshCliV1(["call","g1-m03","read","--input=[]"],{SEMIO_FLEET_MESH_DIR:directory} as NodeJS.ProcessEnv,()=>{},{run,platform:"macos",refuse:text=>said.push(text)})).toBe(2);
  expect(spawned).toBe(0);expect(said.join("\n")).toContain("takes no request object");expect(said.join("\n")).toContain("nimmt kein Anfrageobjekt");expect(said.join("\n")).toContain("no JSON object");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("the real runner writes the input to the stdin of the launch script",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"mesh-stdin-")),lines:string[]=[];
 try{
  fake(directory);
  writeFileSync(join(directory,"mesh.sh"),'#!/bin/sh\nbody=$(cat)\nprintf \'{"ok":true,"echo":%s}\\n\' "$body"\n');
  expect(await runFleetMeshCliV1(["call","g1-m03","read","--input={\"paths\":[\"a\"]}","--json"],environment(directory),line=>lines.push(line),{platform:"macos"})).toBe(0);
  expect(JSON.parse(lines[0]!)).toEqual({ok:true,echo:{paths:["a"]},target:"g1-m03"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
