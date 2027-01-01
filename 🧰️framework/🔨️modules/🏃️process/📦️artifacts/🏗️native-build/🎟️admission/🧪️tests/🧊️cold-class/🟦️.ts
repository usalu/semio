/** 🧊️ Contract: a unit without measurement is estimated by its class (workspace or external), an external unit never above its budget, the size of a unit counts its own sources and never those of nested packages, and a cold estimate above the parent grant never refuses the unit: it runs alone in the whole grant. The pure rules equal an independent Python oracle; a measured estimate above the grant is still refused. */
import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {spawnSync} from "node:child_process";
import {createConnection} from "node:net";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {requireTestToolV1} from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_POLICY_V1,externalSourceV1,predictPeakBytesV1,recordedUnitPeakBytesV1,sourceKlocV1,startAdmissionBrokerV1,unitKeyV1,type AdmitRequestV1,type GrantGrowthPortV1,type UnitObservationV1} from "../../🟦️.ts";
import requests from "../🧫️fixtures/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json";

const MiB=1<<20,base=requests.requests.valid[0]! as unknown as AdmitRequestV1,pass={id:"host-release-00",profile:"release",target:"host"};
type Mount={inline:[string,string][];name:string;path:string};
const mounted=(mount:Mount):string=>mount.inline.map(([name,path])=>`#[path = "${path}"]\nmod ${name} {\n`).join("")+`#[path = "${mount.path}"]\nmod ${mount.name};\n`+"}\n".repeat(mount.inline.length);
const sizeOf=async(tree:(typeof corpus.trees)[number])=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("cold-class"),"cold-tree-"));
 try{
  for(const [path,lines,mods,mounts=[]] of tree.files as unknown as [string,number,string[],Mount[]?][]){mkdirSync(dirname(join(root,path)),{recursive:true});const text=mods.map(mod=>`mod ${mod};\n`).join("")+mounts.map(mounted).join("");writeFileSync(join(root,path),path.endsWith(".rs")?text+"\n".repeat(lines-text.split("\n").length+1):"x");}
  return Math.round(await sourceKlocV1(join(root,"lib.rs"))*1000);
 }finally{rmSync(root,{recursive:true,force:true});}
};

const estimate=(item:(typeof corpus.estimates)[number])=>predictPeakBytesV1([],{kloc:item.kloc,component:null,external:item.external,...item.budgetBytes===null?{}:{budgetBytes:item.budgetBytes}});

test("the corpus states the policy constants of the schema",()=>{
 const policy=ADMISSION_POLICY_V1;
 expect(corpus.policy).toEqual({externalBaseBytes:policy.coldExternalBaseBytes,externalBytesPerKloc:policy.coldExternalBytesPerKloc,floorBytes:policy.floorBytes,workspaceBaseBytes:policy.coldBaseBytes,workspaceBytesPerKloc:policy.coldBytesPerKloc,markers:policy.externalSourceMarkers,skipDirectories:policy.sourceSkipDirectories,manifestFile:policy.packageManifestFile,packageDirectory:policy.packageDirectory});
});

test("cold estimates, the external class and the own source size equal the independent Python oracle",async()=>{
 const result=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual({estimates:corpus.estimates.map(estimate),sources:corpus.sources.map(row=>externalSourceV1(row.source)),trees:await Promise.all(corpus.trees.map(sizeOf))});
 expect(corpus.trees.map(row=>row.lines)).toEqual(await Promise.all(corpus.trees.map(sizeOf)));
 for(const row of corpus.sources)expect(externalSourceV1(row.source),row.source).toBe(row.external);
});

test("unresolved advisory modules fall back to their own source size", async()=>{
 const root=mkdtempSync(join(hermeticScratchRootV1("cold-class"),"cold-missing-"));
 try{
  const entry=join(root,"lib.rs");writeFileSync(entry,"mod missing;\n");
  expect(await sourceKlocV1(entry)).toBe(0.001);
  expect(await sourceKlocV1(entry,root)).toBe(0.001);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an external estimate covers its measured peak, fits the smallest grant and never exceeds its budget",()=>{
 for(const item of corpus.estimates.filter(row=>row.external&&row.budgetBytes!==null)){
  expect(estimate(item),item.id).toBeLessThanOrEqual(item.budgetBytes!);
  if(item.measuredPeakBytes!==null)expect(estimate(item),item.id).toBeGreaterThan(item.measuredPeakBytes);
 }
 expect(estimate(corpus.estimates.find(row=>row.id==="libc-large-flat-crate")!)).toBeLessThan(1536*MiB);
});

const connect=(endpoint:string,request:Record<string,unknown>)=>{
 const socket=createConnection(endpoint),queue:Record<string,unknown>[]=[],readers:((reply:Record<string,unknown>)=>void)[]=[];
 let partial="";
 socket.setTimeout(20000);
 socket.on("timeout",()=>socket.destroy(new Error("Admission reply timed out")));
 socket.on("error",()=>undefined);
 socket.on("connect",()=>socket.write(JSON.stringify(request)+"\n"));
 socket.on("data",chunk=>{partial+=chunk;let next:number;while((next=partial.indexOf("\n"))>=0){const reply=JSON.parse(partial.slice(0,next));partial=partial.slice(next+1);const reader=readers.shift();if(reader)reader(reply);else queue.push(reply);}});
 return {socket,next:()=>queue.length?Promise.resolve(queue.shift()!):new Promise<Record<string,unknown>>((accept,reject)=>{readers.push(accept);socket.once("error",reject);})};
};

const admit=async(row:{parentMiB:number;source:string;measuredMiB:number|null;overheadMiB?:number;growth?:GrantGrowthPortV1;lines?:number})=>{
 const request:AdmitRequestV1={...base,crate:"unit_a",package:"unit-a",crateTypes:["lib"],target:"host",externs:[],pid:1,pass:pass.id,source:row.source,primary:false},key=unitKeyV1(request,pass.profile);
 const history=new Map<string,readonly UnitObservationV1[]>(row.measuredMiB===null?[]:[[key,[{v:1,key,peakRssBytes:row.measuredMiB*MiB,peakChargedBytes:row.measuredMiB*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:row.lines??50_000}]]]);
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history,parentMemoryAllowanceBytes:row.parentMiB*MiB,...row.growth?{growth:row.growth}:{},available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 if(row.overheadMiB)broker.observe({nonRustcBytes:row.overheadMiB*MiB,swapOutBytesPerSecond:null});
 const client=connect(broker.endpoint,request);
 try{let reply=await client.next();if(reply.op==="verdict"&&reply.admitted===false)reply=await client.next();return {reply,predicted:broker.stats().predictedRunningBytes};}finally{client.socket.destroy();await broker.close();}
};

test("a cold unit above the parent grant runs alone in the whole grant instead of being refused; a measured one is still refused",async()=>{
 const directory=mkdtempSync(join(hermeticScratchRootV1("cold-class"),"cold-class-"));
 try{
  const workspace=join(directory,"ws","lib.rs"),external=join(directory,"registry","src","idx","syn-2","lib.rs");
  mkdirSync(join(directory,"ws"),{recursive:true});mkdirSync(join(directory,"registry","src","idx","syn-2"),{recursive:true});
  writeFileSync(workspace,"\n".repeat(50_000));writeFileSync(external,"\n".repeat(50_000));
  const cold=await admit({parentMiB:1536,source:workspace,measuredMiB:null});
  expect(cold.reply).toMatchObject({op:"verdict",admitted:true});
  expect(cold.predicted).toBe(1536*MiB);
  const tiny=await admit({parentMiB:1024,source:external,measuredMiB:null});
  expect(tiny.reply).toMatchObject({op:"verdict",admitted:true});
  expect(tiny.predicted).toBe(Math.ceil(ADMISSION_POLICY_V1.coldExternalBaseBytes+ADMISSION_POLICY_V1.coldExternalBytesPerKloc*50));
  const measured=await admit({parentMiB:1536,source:workspace,measuredMiB:2048});
  expect(measured.reply).toMatchObject({op:"refused",reason:"parent-memory"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("driver overhead inside tolerance needs no ask and outside tolerance has a bounded wait",async()=>{
 const database=new Database(":memory:");
 const parentMiB=1536,measuredMiB=330,availableMegabytes=20000;
 try{for(const {overheadMiB,asks:expectedAsks} of corpus.overheadCases){
  const asks:number[]=[],growth:GrantGrowthPortV1={local:()=>({origin:"h",totalMegabytes:32768,floorMegabytes:2048,interactiveReserveMegabytes:2048,budgetBasisPoints:10000,availableMegabytes}),fleet:()=>[],acquire:async ask=>{asks.push(ask.waitMilliseconds);return {granted:false,reason:"timeout"};}};
  const need=overheadMiB+Math.ceil(1.15*measuredMiB);
  const oracle=database.query("SELECT CAST(((?1 - ?2) * 10000 > ?2 * ?3) OR (?1 > ?4) AS INTEGER) AS asks")
    .get(need,parentMiB,ADMISSION_POLICY_V1.growth.toleranceBasisPoints,availableMegabytes) as {asks:number};
  const result=await admit({parentMiB,source:base.source,measuredMiB,lines:0,overheadMiB,growth});
  expect(result.reply,String(overheadMiB)).toMatchObject({op:"verdict",admitted:true});
  expect(oracle.asks).toBe(expectedAsks);
  expect(asks).toEqual(Array<number>(expectedAsks).fill(ADMISSION_POLICY_V1.growth.overheadWaitMilliseconds));
  expect(result.predicted).toBe(Math.ceil(1.15*measuredMiB*MiB));
 }}finally{database.close();}
 expect(ADMISSION_POLICY_V1.growth.overheadWaitMilliseconds).toBeLessThan(ADMISSION_POLICY_V1.growth.waitMilliseconds);
});

test("a queued unit that stalls on the driver's memory with nothing running is rescued by bounded growth, then runs alone",async()=>{
 const big:AdmitRequestV1={...base,crate:"big_a",package:"big-a",crateTypes:["lib"],target:"host",externs:[],pid:1,pass:pass.id},small:AdmitRequestV1={...base,crate:"small_b",package:"small-b",crateTypes:["lib"],target:"host",externs:[],pid:2,pass:pass.id};
 const seed=(request:AdmitRequestV1,peakMiB:number)=>{const key=unitKeyV1(request,pass.profile);return [key,[{v:1 as const,key,peakRssBytes:peakMiB*MiB,peakChargedBytes:peakMiB*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]] as const;};
 const asks:number[]=[],growth:GrantGrowthPortV1={local:()=>({origin:"h",totalMegabytes:32768,floorMegabytes:2048,interactiveReserveMegabytes:2048,budgetBasisPoints:10000,availableMegabytes:20000}),fleet:()=>[],acquire:async ask=>{asks.push(ask.waitMilliseconds);return {granted:false,reason:"timeout"};}};
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:new Map([seed(big,1100),seed(small,330)]),parentMemoryAllowanceBytes:1536*MiB,growth,waits:{publishMilliseconds:20,progressMilliseconds:0},available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
 broker.registerPass(pass);
 const first=connect(broker.endpoint,big),second=connect(broker.endpoint,small);
 try{
  expect(await first.next()).toMatchObject({op:"verdict",admitted:true});
  expect(await second.next()).toMatchObject({op:"verdict",admitted:false});
  broker.observe({nonRustcBytes:1300*MiB,swapOutBytesPerSecond:null});
  first.socket.write(JSON.stringify({v:1,op:"done",exit:0,peakRssBytes:1100*MiB,userMs:1,sysMs:1,startMs:1,endMs:2,rmetaMs:null})+"\n");
  expect(await second.next()).toMatchObject({op:"verdict",admitted:true});
  expect(asks).toEqual([ADMISSION_POLICY_V1.growth.overheadWaitMilliseconds]);
 }finally{first.socket.destroy();second.socket.destroy();await broker.close();}
});

test("smaller overhead waits only when host room improves",async()=>{
 let time=100_000,availableMegabytes=2200;const asks:number[]=[],growth:GrantGrowthPortV1={local:()=>({origin:"h",totalMegabytes:32768,floorMegabytes:1024,interactiveReserveMegabytes:1024,budgetBasisPoints:10000,availableMegabytes}),fleet:()=>[],acquire:async ask=>{asks.push(ask.extraMegabytes);return {granted:false,reason:"timeout"};}};
 const request:AdmitRequestV1={...base,crate:"cooldown_unit",package:"cooldown-unit",crateTypes:["lib"],target:"host",externs:[],pid:1,pass:pass.id,primary:false},key=unitKeyV1(request,pass.profile),history=new Map([[key,[{v:1 as const,key,peakRssBytes:220*MiB,peakChargedBytes:220*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]);
 const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history,parentMemoryAllowanceBytes:768*MiB,growth,now:()=>time,available:()=>undefined,warden:()=>"calm",cancels:()=>[]});broker.registerPass(pass);
 const run=async()=>{const client=connect(broker.endpoint,request);try{let reply=await client.next();while(reply.op==="verdict"&&reply.admitted===false)reply=await client.next();expect(reply).toMatchObject({op:"verdict",admitted:true});}finally{client.socket.destroy();}for(let i=0;i<100&&broker.stats().running;i++)await new Promise(resolve=>setTimeout(resolve,1));expect(broker.stats().running).toBe(0);};
 try{broker.observe({nonRustcBytes:2200*MiB,swapOutBytesPerSecond:null});await run();expect(asks).toHaveLength(1);time+=ADMISSION_POLICY_V1.nonRustcWindowMs+1;broker.observe({nonRustcBytes:1300*MiB,swapOutBytesPerSecond:null});await run();expect(asks).toHaveLength(1);availableMegabytes=10000;await run();expect(asks).toHaveLength(2);}finally{await broker.close();}
});

test("a cold final link of a unit with a recorded peak class is forecast at that peak, never at the generic final-link budget, so the grant sized for its crate graph admits it",async()=>{
 const directory=mkdtempSync(join(hermeticScratchRootV1("cold-class"),"cold-recorded-"));
 try{
  const source=join(directory,"main.rs");writeFileSync(source,"\n".repeat(1000));
  const request:AdmitRequestV1={...base,crate:"repo",package:"semio-framework-repo-cli",crateTypes:["bin"],target:"host",externs:[],pid:1,pass:pass.id,source,primary:true,emitsLink:true};
  expect(recordedUnitPeakBytesV1(request)).toBe(1450*MiB);
  expect(recordedUnitPeakBytesV1({...request,crate:"unlisted"})).toBeUndefined();
  expect(recordedUnitPeakBytesV1({...request,crateTypes:["cdylib"]})).toBeUndefined();
  const broker=await startAdmissionBrokerV1({physicalBytes:16*1024*MiB,history:new Map(),parentMemoryAllowanceBytes:2048*MiB,available:()=>undefined,warden:()=>"calm",cancels:()=>[]});
  broker.registerPass(pass);
  const client=connect(broker.endpoint,request);
  try{
   let reply=await client.next();if(reply.op==="verdict"&&reply.admitted===false)reply=await client.next();
   expect(reply).toMatchObject({op:"verdict",admitted:true});
   expect(broker.stats().predictedRunningBytes).toBe(predictPeakBytesV1([1450*MiB],{kloc:0,component:null}));
   expect(broker.stats().predictedRunningBytes).toBeLessThan(2048*MiB);
  }finally{client.socket.destroy();await broker.close();}
 }finally{rmSync(directory,{recursive:true,force:true});}
});
