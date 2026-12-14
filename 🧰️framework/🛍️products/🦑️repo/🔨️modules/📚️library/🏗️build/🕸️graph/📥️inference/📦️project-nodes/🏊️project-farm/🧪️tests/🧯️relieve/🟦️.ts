/** 🧯️ Contract: a declined adoption whose reason is the full optional quota asks the running writer to relieve it once and adopts again; only a refusal that stays ends the farm. The rows are language-agnostic (`🔣️.json`, decided the same by the Python oracle `🐍️.py`). */
import {expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {EventEmitter} from "node:events";
import {openProjectFarmV1} from "../../🟨️.mjs";
import {inferenceRecordIdentityV1} from "../../../../../../👁️observation/🟨️.mjs";
import {graphFarmIdentityV1} from "../../🪆️captured/🟨️.mjs";
import {GRAPH_FARM_POLICY_V1} from "../../🏊️pool/🟨️.mjs";
import {farmGrantEnvironmentV1} from "../🧫️fixtures/🎟️grant/🟨️.mjs";

class Worker extends EventEmitter{
 connected=true;exitCode:number|null=null;signalCode:string|null=null;runs=0;
 constructor(){super();setImmediate(()=>this.emit("message",{type:"ready",pid:1,identity:graphFarmIdentityV1(inferenceRecordIdentityV1())}));}
 send(message:{type:string;id?:number}){
  if(message.type==="run"){this.runs++;setImmediate(()=>this.emit("message",{type:"result",id:message.id,reply:{names:["inference/np/000000000000000000000000-aaaaaaaaaaaa.json"],cpuMilliseconds:1},rssMegabytes:1}));}
  else if(message.type==="shutdown"){this.exitCode=0;setImmediate(()=>this.emit("exit"));}
  return true;
 }
 kill(){this.exitCode=0;setImmediate(()=>this.emit("exit"));return true;}
}

const rows=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")).rows as {name:string;first:string|null;relieved:boolean|null;second:string|null;outcome:string;relieves:number}[];

for(const row of rows)test("relieve row: "+row.name,async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"graph-farm-relieve-")),lines:string[]=[];let adoptions=0,relieves=0;
 try{
  const farm=openProjectFarmV1({workspaceRoot:root,context:{registry:null},contracts:{},launch:null,projects:566,commandInputs:null,projectsByRoot:new Map(),componentRoots:[],environment:farmGrantEnvironmentV1(root,"farm_relieve_1"),processed:()=>24,cores:10,
   write:(line:string)=>{lines.push(line);},
   spawnProcess:(()=>new Worker()) as never,
   request:(()=>({granted:Promise.resolve(undefined),release:()=>{}})) as never,
   relieve:(async()=>{relieves++;return row.relieved===true;}) as never,
   adopt:((_root:string,_staging:string,names:readonly string[])=>{adoptions++;const reason=adoptions===1?row.first:row.second;return reason===null?{published:names.length,present:0,declined:false}:{published:0,present:0,declined:true,reason};}) as never})!;
  const job=(name:string)=>({name,root:name,json:{},native:false,pipeline:false,nativeRoot:name,selectedInputs:[],head:[],cacheKey:"0".repeat(24)});
  for(let index=0;index<GRAPH_FARM_POLICY_V1.minimumProjects;index++)await farm.prepare(job("miss"+index));
  await new Promise<number>(done=>farm.onReady(done));
  const adopted=await farm.prepare(job("first"));
  expect(relieves).toBe(row.relieves);
  expect(adopted).toBe(row.outcome==="adopted");
  expect(lines.some(line=>line.includes("no more worker processes"))).toBe(row.outcome==="degraded");
  await farm.close();
 }finally{rmSync(root,{recursive:true,force:true});}
});
