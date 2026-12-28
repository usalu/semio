/** 🪤️ Contract: a grant row of another format (older or newer), or one that does not validate, is isolated as the held reservation of its owner and never refuses the whole ledger or any other request, is announced with its process, and goes when that process ends; the format identity moves with the grant definition.
 * @see ./🧫️fixtures/🔣️.json
 * @see ../../📏️decision/🟦️.ts */
import {createHash} from "node:crypto";
import {ownProcessIdentityV1,processIdentityForPidV1} from "../../../../🔖️identity/🟦️.ts";
import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {describeForeignHostGrantV1,describeHostHolderCommandV1,formatHostCapacityV1,foreignHostGrantV1,newHostCapacityIdV1,withHostCapacityV1,hostGrantFormatV1,isCurrentFormatHostGrantV1,readHostCapacityPolicyV1,readHostCapacityStatusV1,type HostSampleV1} from "../../🟦️.ts";
import {committedHostMegabytesV1} from "../../📏️decision/🟦️.ts";
import {hostBootAtV1,prepare,readGrants} from "../../🎫️gate/📖️status/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import decisionFixture from "../🧫️fixtures/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=testPythonV1()!,oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const model=(value:unknown):any=>{const done=Bun.spawnSync([python,"-I",oracle,JSON.stringify(value)]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout));};
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"fr-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const policy=readHostCapacityPolicyV1({...decisionFixture.policy,wait:{...decisionFixture.policy.wait,staleMilliseconds:60000}});
const protocol=schema.definitions.Protocol.const;
const host:HostSampleV1={version:1,atMs:0,platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:null};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};

const sidecar=(item:{format:unknown})=>item.format===null?undefined:{format:item.format};
const commands=fixture.commands.map(item=>({command:item.command,repository:item.repository??fixture.repository,home:item.home??fixture.home}));
const pack=()=>({current:fixture.current,fallbackMegabytes:fixture.fallbackMegabytes,machineMegabytes:fixture.machineMegabytes,maximumJobs:fixture.maximumJobs,rows:fixture.rows.map(item=>({row:item.row,format:item.format,stats:(item as {stats?:unknown}).stats})),commands});
const sorted=(value:unknown):unknown=>Array.isArray(value)?value.map(sorted):value!==null&&typeof value==="object"?Object.fromEntries(Object.entries(value).filter(([key])=>key!=="description").sort(([a],[b])=>a<b?-1:1).map(([key,item])=>[key,sorted(item)])):value;

test("the fixture and the shipped protocol name the same current format",()=>{
 expect(fixture.current).toBe(protocol.grantFormat);
 expect(fixture.fallbackMegabytes).toBe(protocol.foreignGrantFallbackMegabytes);
 expect(fixture.maximumJobs).toBe(protocol.maximumJobs);
});

test("a change of the grant definition raises the format identity",()=>{
 const{Grant,Handover,Phase,GrantFormat}=schema.definitions,fingerprint=createHash("sha256").update(JSON.stringify(sorted({Grant,Handover,Phase,GrantFormat}))).digest("hex");
 const known=(fixture.fingerprints as Record<string,string>)[String(protocol.grantFormat)];
 expect(known,`Grant, Handover, Phase or GrantFormat changed: raise Protocol.grantFormat and record the new fingerprint ${fingerprint} for it in the fixture`).toBe(fingerprint);
});

test("the stand-in of every foreign row equals the independent model",()=>{
 const expected=model(pack());
 fixture.rows.forEach((item,index)=>{
  const format=hostGrantFormatV1(sidecar(item)),row=foreignHostGrantV1({id:"fixturerow1",value:item.row,format,modifiedAtMs:5,machineMegabytes:fixture.machineMegabytes,stats:(item as {stats?:unknown}).stats}),{cpu,observed,...want}=expected.rows[index];
  expect(row.cpu,item.name).toBe(cpu);
  expect(isCurrentFormatHostGrantV1(item.row,format),item.name).toBe(false);
  expect({relation:row.foreign!.relation,megabytes:row.reservedMegabytes,declared:row.foreign!.declared},item.name).toEqual(want);
  expect({relation:item.relation,megabytes:item.megabytes,declared:item.declared},item.name).toEqual(want);
  expect(row.observedMegabytes,item.name).toBe(observed);
  expect(item.observed,item.name).toBe(observed);
 });
 expect(expected.held).toBe(fixture.rows.reduce((sum,item)=>sum+item.megabytes,0));
});

test("a live foreign row beside a current one is counted, never refuses the ledger and `repo capacity status` lists it with its holder",async()=>{
 const directory=prepare(fresh()),now=Date.now(),boot=hostBootAtV1(directory,now),grants=join(directory,"grants");
 mkdirSync(grants,{recursive:true});
 fixture.rows.forEach((item,index)=>{const id=`foreignrow${index}`;if(item.format!==null)writeFileSync(join(grants,`${id}.format`),JSON.stringify({format:item.format}));writeFileSync(join(grants,`${id}.json`),JSON.stringify(Array.isArray(item.row)?item.row:{...item.row,id,pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:boot,admittedAtMs:now}));});
 writeFileSync(join(grants,"currentrow0.format"),JSON.stringify({format:protocol.grantFormat}));writeFileSync(join(grants,"currentrow0.json"),JSON.stringify({id:"currentrow0",operation:"run",jobs:1,cpu:1,reservedMegabytes:1000,admittedAtMs:now,observedMegabytes:null,priority:"interactive",pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:boot}));
 const rows=readGrants(directory,now,policy,undefined,undefined,false);
 expect(rows).toHaveLength(fixture.rows.length+1);
 expect(rows.filter(row=>row.foreign===undefined).map(row=>row.id)).toEqual(["currentrow0"]);
 expect(rows.reduce((sum,row)=>sum+row.reservedMegabytes,0)).toBe(1000+model(pack()).held);
 expect(rows.filter(row=>row.cpu>protocol.maximumJobs)).toEqual([]);
 const status=await readHostCapacityStatusV1({directory,policy,control,sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0})});
 expect(status.grants).toHaveLength(rows.length);
 const inline=status.grants.find(row=>row.id==="foreignrow0")!;
 for(const language of ["en","de"] as const){
  const line=formatHostCapacityV1(language,"grantForeign",{id:inline.id,pid:inline.pid,reserved:inline.reservedMegabytes,seconds:1,...describeForeignHostGrantV1(language,inline.foreign!)});
  expect(line).toContain(`pid ${process.pid}`);
  expect(line).toContain(language==="en"?"older format":"älteres Format");
 }
 expect(formatHostCapacityV1("en","foreignGrant",{id:"a",pid:7,reserved:1,...describeForeignHostGrantV1("en",foreignHostGrantV1({id:"a",value:{},format:protocol.grantFormat+1,modifiedAtMs:1,machineMegabytes:fixture.machineMegabytes}).foreign!)})).toContain(`newer format ${protocol.grantFormat+1} (this reader: ${protocol.grantFormat})`);
});

test("three large live rows of a newer format on a machine of 16 GB leave room for a tool build: what their processes hold is charged once, not beside the free memory it is missing from",()=>{
 const directory=prepare(fresh()),now=Date.now(),boot=hostBootAtV1(directory,now),grants=join(directory,"grants"),held=[[3919,3700],[1536,1400],[640,600]] as const;
 held.forEach(([reserved,observed],index)=>{const id=`newerlarge${index}`;writeFileSync(join(grants,`${id}.format`),JSON.stringify({format:protocol.grantFormat+1}));writeFileSync(join(grants,`${id}.stats`),JSON.stringify({observedTree:{megabytes:observed}}));writeFileSync(join(grants,`${id}.json`),JSON.stringify({id,operation:"run",jobs:1,cpu:1,reservedMegabytes:reserved,admittedAtMs:now-3600000,observedMegabytes:null,pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:boot}));});
 const rows=readGrants(directory,now,policy,undefined,undefined,false),beside=(ledger:typeof rows)=>ledger.reduce((sum,row)=>sum+committedHostMegabytesV1(policy,row,now)-(row.observedMegabytes??0),0);
 expect(rows.map(row=>row.observedMegabytes).sort((a,b)=>b!-a!)).toEqual([3700,1400,600]);
 expect(beside(rows)).toBeLessThanOrEqual(395);
 expect(beside(rows.map(row=>({...row,observedMegabytes:null})))).toBeGreaterThan(1536);
});

test("a foreign row is released when its owner ends and a row without an owner when its heartbeat is stale",()=>{
 const directory=prepare(fresh()),now=Date.now(),boot=hostBootAtV1(directory,now),grants=join(directory,"grants"),dead=join(grants,"deadowner001.json"),orphan=join(grants,"ownerless001.json");
 writeFileSync(dead,JSON.stringify({...fixture.rows[0]!.row,id:"deadowner001",pid:2147483647,startMs:now-3600000,bootAtMs:boot,admittedAtMs:now}));
 writeFileSync(orphan,"{");
 expect(readGrants(directory,now,policy).map(row=>row.id)).toEqual(["ownerless001"]);
 expect(existsSync(dead)).toBe(false);
 utimesSync(orphan,new Date(now-policy.wait.staleMilliseconds-1000),new Date(now-policy.wait.staleMilliseconds-1000));
 expect(readGrants(directory,now,policy)).toEqual([]);
 expect(existsSync(orphan)).toBe(false);
});

test("a grant row of the previous format is accounted like a current row while its holder lives (its start recorded or else resolved from the process table), and released when the holder ended or the pid was reused",()=>{
 const directory=prepare(fresh()),now=Date.now(),boot=hostBootAtV1(directory,now),grants=join(directory,"grants"),own=ownProcessIdentityV1().startMs;
 mkdirSync(grants,{recursive:true});
 const put=(id:string,over:object)=>{writeFileSync(join(grants,`${id}.format`),JSON.stringify({format:protocol.grantFormat-1}));writeFileSync(join(grants,`${id}.json`),JSON.stringify({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:768,admittedAtMs:own+1000,observedMegabytes:40,priority:"batch",pid:process.pid,bootAtMs:boot,retainReservation:true,...over}));};
 put("previouslive",{});put("previousstart",{startMs:own,admittedAtMs:own+1000});put("previousdead",{pid:2147483647});put("previousreuse",{admittedAtMs:own-3_600_000});
 const rows=readGrants(directory,now,policy,pid=>pid===process.pid?own:undefined);
 expect(rows.map(row=>row.id)).toEqual(["previouslive","previousstart"]);
 expect(rows[0]!.foreign).toBeUndefined();expect(rows[0]).toMatchObject({reservedMegabytes:768,observedMegabytes:40,startMs:own});
 expect(existsSync(join(grants,"previousdead.json"))).toBe(false);expect(existsSync(join(grants,"previousreuse.json"))).toBe(false);expect(existsSync(join(grants,"previouslive.json"))).toBe(true);
});

test("the shown command line of a holder equals the independent model and names no argument but its script",()=>{
 const expected=model(pack()).commands;
 fixture.commands.forEach((item,index)=>{
  const shown=describeHostHolderCommandV1(item.command,commands[index]!.repository,commands[index]!.home);
  expect(shown,item.name).toBe(item.shown);expect(expected[index],item.name).toBe(item.shown);expect(shown,item.name).not.toContain("hunter2");
 });
});

const newerRow=(directory:string,id:string,content:string)=>{mkdirSync(join(directory,"grants"),{recursive:true});writeFileSync(join(directory,"grants",`${id}.format`),JSON.stringify({format:protocol.grantFormat+1}));writeFileSync(join(directory,"grants",`${id}.json`),content);};
const held=(directory:string,pid:number,startMs:number,over:object={})=>JSON.stringify({id:"newerrow0001",operation:"run",jobs:1,cpu:1,reservedMegabytes:4000,admittedAtMs:Date.now(),observedMegabytes:null,pid,startMs,bootAtMs:hostBootAtV1(directory,Date.now()),addedByTheNewerFormat:true,...over});
const admit=async(directory:string,lines:string[],language="en_US.UTF-8")=>await withHostCapacityV1({directory,policy,control,environment:{LANG:language},write:(line:string)=>lines.push(line),sample:async()=>({host:{...host,atMs:Date.now()},swappedOutMegabytes:0}),
 request:{id:newHostCapacityIdV1(),operation:"run",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1000,perJobMegabytes:0,cpuPerJob:1},immediate:true},async()=>readGrants(directory,Date.now(),policy,undefined,undefined,false));

test("a live row of a newer format stops nobody: several requests pass, its megabytes stay counted and its process is named once in the chosen language",async()=>{
 const locale={LANG:process.env.LANG,LC_ALL:process.env.LC_ALL,LC_CTYPE:process.env.LC_CTYPE};
 for(const name in locale)delete process.env[name];
 for(const[language,named]of[["en_US.UTF-8","held by pid"],["de_DE.UTF-8","gehalten von pid"]]as const){
  const directory=prepare(fresh()),script=join(fresh(),"📜️holder.ts");
  writeFileSync(script,"setInterval(()=>{},1000);");
  const child=spawn(process.execPath,[script,"--token=hunter2"],{stdio:"ignore"});
  try{
   await new Promise(done=>setTimeout(done,500));
   const startMs=processIdentityForPidV1(child.pid!).startMs,lines:string[]=[];
   newerRow(directory,"newerrow0001",held(directory,child.pid!,startMs));
   for(const _ of[1,2,3]){const rows=await admit(directory,lines,language);expect(rows.find(row=>row.id==="newerrow0001")?.reservedMegabytes).toBe(4000);expect(rows).toHaveLength(2);}
   const announced=lines.filter(line=>line.includes("newerrow0001"));
   expect(announced).toHaveLength(1);
   expect(announced[0]).toContain(`${named} ${child.pid} (`);
   expect(announced[0]).toContain(new Date(startMs).toISOString().slice(0,19)+"Z");
   expect(announced[0]).toContain("📜️holder.ts)");
   expect(announced[0]).not.toContain("hunter2");
  }finally{child.kill("SIGKILL");}
 }
 for(const[name,value]of Object.entries(locale))if(value!==undefined)process.env[name]=value;
},60000);

test("a row of a newer format whose process ended is gone at once, also when only its pid can be read",async()=>{
 const directory=prepare(fresh()),path=(id:string)=>join(directory,"grants",`${id}.json`);
 newerRow(directory,"newerrow0001",held(directory,2147483647,Date.now()-3600000));
 newerRow(directory,"newerrow0002",JSON.stringify({pid:2147483647,shape:"unknown"}));
 newerRow(directory,"newerrow0003",JSON.stringify({pid:process.pid,shape:"unknown"}));
 expect((await admit(directory,[])).map(row=>row.id).filter(id=>id.startsWith("newer"))).toEqual(["newerrow0003"]);
 expect([1,2,3].map(index=>existsSync(path(`newerrow000${index}`)))).toEqual([false,false,true]);
});

test("a row of a newer format with unreadable content is counted at the fallback until it is stale",async()=>{
 const directory=prepare(fresh()),path=join(directory,"grants","newerrow0001.json");
 newerRow(directory,"newerrow0001","{");
 const rows=await admit(directory,[]);
 expect(rows.find(row=>row.id==="newerrow0001")?.reservedMegabytes).toBe(protocol.foreignGrantFallbackMegabytes);
 const past=new Date(Date.now()-policy.wait.staleMilliseconds-1000);utimesSync(path,past,past);
 expect((await admit(directory,[])).filter(row=>row.id==="newerrow0001")).toEqual([]);
 expect(existsSync(path)).toBe(false);
});

test("an absurd size or core count in a newer row neither blocks every request nor counts as nothing",async()=>{
 for(const over of[{reservedMegabytes:-1},{reservedMegabytes:"a lot"},{reservedMegabytes:1e12},{cpu:1e9}]){
  const directory=prepare(fresh());
  newerRow(directory,"newerrow0001",held(directory,process.pid,ownProcessIdentityV1().startMs,over));
  const row=(await admit(directory,[])).find(item=>item.id==="newerrow0001")!;
  expect(row.reservedMegabytes,JSON.stringify(over)).toBe("cpu"in over?4000:protocol.foreignGrantFallbackMegabytes);
  expect(row.cpu,JSON.stringify(over)).toBe(1);
 }
});
