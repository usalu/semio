import {Database} from "bun:sqlite";
import serviceDemand from "./service-demand.json" with {type:"json"};
import serviceDemandSchema from "./service-demand.schema.json" with {type:"json"};
/** 🛰️ Contract: a resident interactive server (a stdio protocol server above all) answers its handshake at once, whatever the host memory pressure: the capacity grant of its root command is requested in the background and only delays the grant, never the body. A command that is no resident server still waits for its grant before it starts.
 * @see ../🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PassThrough} from "node:stream";
import Ajv from "ajv";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readHostCapacityPolicyV1,readHostEstimateStoreV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {withRootCommandCapacityV1} from "../../🟦️.ts";
import {residentRootPriorMegabytesV1,residentServerNoticeV1,residentServerV1,residentServiceLineageV1,residentServiceMegabytesV1,residentServiceReservationV1,type ResidentServerTableV1} from "../🟦️.ts";
import table from "../🔣️.json" with {type:"json"};
import tableSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json";
import corpusSchema from "./🧬️schema/🔣️.json";

const python=requirePinnedTestToolV1("python"),oracle=join(import.meta.dir,"./🐍️oracle/🐍️.py"),rows=table as ResidentServerTableV1;
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"resident-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,heartbeatMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const host=(availableMegabytes:number):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:8,totalMegabytes:16384,availableMegabytes,pressure:"critical",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:0});
const pressured=async()=>({host:host(10),swappedOutMegabytes:0});
const grants=(directory:string)=>{try{return readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")).map(name=>JSON.parse(readFileSync(join(directory,"grants",name),"utf8")));}catch{return[];}};

const serve=(input:PassThrough,output:PassThrough):(()=>Promise<void>)=>()=>new Promise<void>(done=>{
 input.setEncoding("utf8");
 let buffer="";
 input.on("data",chunk=>{
  buffer+=chunk;
  for(let at=buffer.indexOf("\n");at>=0;at=buffer.indexOf("\n")){
   const message=JSON.parse(buffer.slice(0,at)) as {id?:number;method:string};buffer=buffer.slice(at+1);
   if(message.method==="initialize")output.write(JSON.stringify({jsonrpc:"2.0",id:message.id,result:{protocolVersion:"2025-06-18",capabilities:{},serverInfo:{name:"probe",version:"1"}}})+"\n");
   if(message.method==="shutdown")done();
  }
 });
});
const handshake=async(background:boolean,directory:string,lines:string[],deadlineMilliseconds:number):Promise<number|undefined>=>{
 const input=new PassThrough(),output=new PassThrough(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv;
 const server=withRootCommandCapacityV1("root:dev mcp stdio os",serve(input,output),{environment,directory,policy,write:line=>lines.push(line),sample:pressured,background,noticeMilliseconds:50});
 server.catch(()=>undefined);
 const started=performance.now();
 const reply=new Promise<number|undefined>(accept=>{output.once("data",()=>accept(performance.now()-started));setTimeout(()=>accept(undefined),deadlineMilliseconds);});
 input.write(JSON.stringify({jsonrpc:"2.0",id:1,method:"initialize",params:{}})+"\n");
 const took=await reply;
 if(background)await Bun.sleep(200);
 input.write(JSON.stringify({jsonrpc:"2.0",method:"shutdown"})+"\n");
 if(background)await server;
 return took;
};

test("the table and the corpus are closed by their schemas",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(tableSchema,table),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(corpusSchema,corpus),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(tableSchema,{...table,rows:[{segments:[]}]})).toBe(false);
 expect(ajv.validate(tableSchema,{...table,messages:{en:table.messages.en}})).toBe(false);
});

test("every row is read like the independent Python implementation and holds its authored expectation",()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({table,rows:corpus.rows.map(row=>row.args)}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout) as boolean[];
 for(const [index,row] of corpus.rows.entries()){
  expect(residentServerV1(row.args),row.name).toBe(answers[index]!);
  expect(answers[index],`authored expectation of ${row.name}`).toBe(row.resident);
 }
});

test("a stdio server books its measured footprint as a retained interactive service, every other root command the flat command grant, as the independent Python implementation reads it",async()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({table,service:true,rows:corpus.rows.map(row=>row.args)}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout) as (number|null)[];
 for(const [index,row] of corpus.rows.entries()){
  expect(residentServiceMegabytesV1(row.args)??null,row.name).toBe(answers[index]!);
  expect(answers[index],`authored expectation of ${row.name}`).toBe(row.serviceMegabytes);
  if("rootPriorMegabytes" in row)expect(residentRootPriorMegabytesV1(row.args,policy),row.name).toBe(row.rootPriorMegabytes);
 }
 const directory=fresh(),open=new PassThrough(),sink=new PassThrough();
 const calm=async()=>({host:{...host(9000),pressure:"normal" as const},swappedOutMegabytes:0});
 const server=withRootCommandCapacityV1("root:dev mcp stdio os",serve(open,sink),{environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv,directory,policy,write:()=>undefined,sample:calm,background:true,noticeMilliseconds:50,service:true,megabytes:residentServiceMegabytesV1(["dev","mcp","stdio","os"])});
 server.catch(()=>undefined);
 let row:Record<string,unknown>|undefined;
 for(let tries=0;tries<100&&row===undefined;tries++){row=grants(directory)[0];if(row===undefined)await Bun.sleep(20);}
 expect(row?.operation).toBe("interactive-service");
 expect(row?.reservedMegabytes).toBe(1024);
 expect(row?.retainReservation).toBe(true);
 open.write(JSON.stringify({jsonrpc:"2.0",method:"shutdown"})+"\n");
 await server;
});

test("the notice is written in English and in German with the label filled in",()=>{
 expect(residentServerNoticeV1("root:dev mcp stdio os",{LANG:"en_US.UTF-8"})).toContain("root:dev mcp stdio os answers first");
 expect(residentServerNoticeV1("root:dev mcp stdio os",{LANG:"de_DE.UTF-8"})).toContain("antwortet zuerst");
});

test("under host memory pressure a resident server answers initialize within 2 s while its grant waits with progress lines, and the wait ends with the server",async()=>{
 const directory=fresh(),lines:string[]=[];
 const took=await handshake(true,directory,lines,2000);
 expect(took,"initialize answered").toBeDefined();
 expect(took!).toBeLessThan(2000);
 expect(lines.some(line=>line.includes("answers first")),lines.join("\n")).toBe(true);
 expect(grants(directory)).toEqual([]);
});

test("the same server behind a blocking grant is still waiting for host memory after 2 s: the handshake would miss the connect timeout",async()=>{
 const directory=fresh(),lines:string[]=[];
 const took=await handshake(false,directory,lines,1000);
 expect(took).toBeUndefined();
 expect(lines.some(line=>line.includes("[capacity] waiting")),lines.join("\n")).toBe(true);
});

test("without pressure a resident server still holds a labelled grant of this process while its body runs",async()=>{
 const directory=fresh(),environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv;
 let inside:{label?:string;pid:number}[]=[];
 await withRootCommandCapacityV1("root:dev hub",async()=>{await Bun.sleep(300);inside=grants(directory).map(row=>({label:row.label,pid:row.pid}));},{environment,directory,policy,write:()=>undefined,sample:async()=>({host:{...host(9000),pressure:"normal"},swappedOutMegabytes:0}),background:true});
 expect(inside).toEqual([{label:"root:dev hub",pid:process.pid}]);
 expect(grants(directory)).toEqual([]);
});

test("a resident stdio service learns down to the idle floor",async()=>{
 const directory=fresh(),stdio=["dev","mcp","stdio","os"],calm=async()=>({host:{...host(9000),pressure:"normal" as const},swappedOutMegabytes:0});
 expect(residentServiceReservationV1(stdio,policy,{version:1,classes:{}},Date.now())).toBe(1024);
 expect(residentServiceReservationV1(["dev","hub"],policy,{version:1,classes:{}},Date.now())).toBeUndefined();
 for(let run=0;run<5;run++){
  const server=withRootCommandCapacityV1("root:dev mcp stdio",async(_environment,pending)=>{
   await pending;let row:Record<string,unknown>|undefined;
   for(let tries=0;tries<100&&row===undefined;tries++){row=grants(directory)[0];if(row===undefined)await Bun.sleep(20);}
   writeFileSync(join(directory,"grants",`${row!.id}.json`),JSON.stringify({...row,observedMegabytes:36}));
  },{environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory,LANG:"en_US.UTF-8"} as NodeJS.ProcessEnv,directory,policy,write:()=>undefined,sample:calm,service:true,megabytes:1024,retainReservation:true});
  await server;
 }
 const store=readHostEstimateStoreV1(directory),learned=residentServiceReservationV1(stdio,policy,store,Date.now());
 expect(Object.keys(store.classes)).toContain(residentServiceLineageV1(stdio).at(-1)!);
 expect(learned).toBe(policy.memory.idle!.serviceKeepMegabytes!);
 expect(learned).toBeGreaterThanOrEqual(policy.memory.idle!.serviceKeepMegabytes!);
 expect(residentServiceReservationV1(["dev","mcp","stdio"],policy,store,Date.now())).toBe(learned);
});

test("the playground root books a declared grant for itself (root and Vite worker, never the stages it starts), every other command the flat command grant, and the table validates against its schema",()=>{
 expect(residentRootPriorMegabytesV1(["dev","playground","bim","react","prototype"],policy)).toBe(1024);
 for(const args of [["dev","hub"],["dev","mcp","stdio"],["dev","storybook"],["os","run","--watch"],["dev","other"]])expect(residentRootPriorMegabytesV1(args,policy)).toBeUndefined();
 const rows:ResidentServerTableV1={version:1,rows:[{segments:["dev","x"],priorMegabytes:300}],learning:{stepMegabytes:256},messages:{en:{background:"{label}"},de:{background:"{label}"}}};
 expect(residentRootPriorMegabytesV1(["dev","x","y"],policy,rows)).toBe(300);
 expect(new Ajv({strict:false}).validate(tableSchema,table),"the closed schema knows priorMegabytes").toBe(true);
});

test("the five WFC playground roots reserve enough for the measured warm publication peak",()=>{
 const database=new Database(":memory:");
 try{
  const {reserved}=database.query("select cast((?1 + 1023) / 1024 as integer) * 1024 as reserved").get(1729) as {reserved:number};
  for(const variant of ["bitmap","grid2d","wfc2d","grid3d","wfc3d"])expect(residentRootPriorMegabytesV1(["dev","playground",variant,"react","prototype"],policy)).toBe(reserved);
 }finally{database.close();}
});

test("service demand stays between the idle floor and the prior",()=>{
 expect(new Ajv({strict:true}).validate(serviceDemandSchema,serviceDemand)).toBe(true);
 const db=new Database(":memory:"),now=Date.now(),args=["dev","mcp","stdio","os"],key=residentServiceLineageV1(args).at(-1)!;
 try{for(const row of serviceDemand){
  const oracle=db.query("select case when ?1=0 then 1024 else min(1024,max(64,cast(?1*1.25+0.5 as integer))) end booked").get(row.peak) as {booked:number};expect(oracle.booked,row.id).toBe(row.booked);
  const samples=row.peak===0?[]:Array.from({length:5},()=>({atMs:now,ratioBasisPoints:Math.round(row.peak*10000/1024),activeMilliseconds:1000,peakAtMilliseconds:1000,peakMegabytes:row.peak}));
  const store={version:1 as const,classes:{[key]:{samples}}},actual=residentServiceReservationV1(args,policy,store,now);
  expect(actual,row.id).toBe(row.booked);
 }}finally{db.close();}
});
