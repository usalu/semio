/** 🙅️ Contract: a machine refusal (exit 75, too little disk or memory, an installed package that cannot be resolved) is no verdict on a crate: the job is yielded to another machine, no row, ticket or blame is made, a machine below the disk floor claims nothing and says why, and a job every fit machine refused ends as not judged. Checked against an independent Python model.
 * @see ../../💪️fitness/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import blame from "../🧱️blame/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {healthFormatV1,healthMergeV1,healthRecordJudgedV1,healthSectionV1,validateHealthDocumentV1,type HealthLandingV1,type HealthRecordV1} from "../../🟦️.ts";
import {HEALTH_DISK_FLOOR_BYTES_V1,healthUnfitV1,type HealthUnfitV1} from "../../💪️fitness/🟦️.ts";
import {healthRefusedV1} from "../../🚧️failures/🟦️.ts";
import {healthRoundV1,type HealthRoundPortsV1,type HealthRunRequestV1} from "../../🏃️round/🟦️.ts";
import {rustGraphOfIndexV1} from "../../../🦀️rust-change/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const crates=blame.crates,landings=blame.landings as readonly HealthLandingV1[];
const graph=rustGraphOfIndexV1({byDirectory:new Map(crates.map(row=>[row.dir,row.name] as const)),dependencies:new Map(crates.map(row=>[row.name,row.needs] as const)),workspaces:new Map(crates.map(row=>[row.name,row.workspace] as const))});
const oracle=()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","..","🔣️.json"),String(HEALTH_DISK_FLOOR_BYTES_V1),join(import.meta.dir,"..","..","..","🌐️remote-execution","🌡️load","🧬️schema","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {verdicts:Record<string,boolean>;fitness:Record<string,string|null>;notJudged:[string,number][];failed:string[]};
};
const disk=fixture.verdicts[0]!.fault;
const world=(store:HealthRecordV1[],options:{origin?:string;run?:(request:HealthRunRequestV1)=>{code:number;stdout:string;stderr:string};unfit?:()=>HealthUnfitV1|undefined;notices?:string[];ran?:HealthRunRequestV1[];at?:()=>number;tickets?:()=>void}={}):HealthRoundPortsV1=>({
 now:options.at??(()=>1_000_000),landings:()=>landings.slice(0,3),records:()=>[...store],publish:(_s,record)=>{expect(validateHealthDocumentV1("Record",record)).toEqual([]);const at=store.findIndex(item=>item.origin===record.origin);if(at<0)store.push(record);else store[at]=record;},
 graph:()=>graph,source:()=>(crate:string)=>crates.find(row=>row.name===crate)!.source,self:{origin:options.origin??"m01",load:0,cores:8,freeMegabytes:16384},peers:()=>[],languages:["en","de"],environment:{},
 busy:async()=>false,sleep:async()=>{},tickets:async()=>{options.tickets?.();return [];},notice:line=>options.notices?.push(line),fitness:async()=>options.unfit?.(),
 run:async request=>{options.ran?.push(request);return (options.run??(()=>({code:75,stdout:"",stderr:disk})))(request);},
});
const round=(store:HealthRecordV1[],ports:HealthRoundPortsV1,origin="m01")=>healthRoundV1({root:"/live",origin,store:"s"},ports,policy as never);

test("a refusal and the fitness of a machine are decided like the fixture and the Python model",()=>{
 const model=oracle();
 for(const row of fixture.verdicts){
  expect([row.id,row.errors===0&&healthRefusedV1(row.code,row.fault)]).toEqual([row.id,row.refused]);
  expect([row.id,model.verdicts[row.id]]).toEqual([row.id,row.refused]);
 }
 for(const row of fixture.fitness){
  const got=healthUnfitV1({origin:"origin" in row?row.origin as string:undefined,freeBytes:row.freeBytes??undefined,loadPerCore:row.loadPerCore??undefined});
  expect([row.id,got?.code??null]).toEqual([row.id,row.unfit]);
  expect([row.id,model.fitness[row.id]]).toEqual([row.id,row.unfit]);
  if(got!==undefined)expect(got.en.length>0&&got.de.length>0&&got.en!==got.de).toBe(true);
 }
});

test("a coordinator takes no health job, idle or loaded, and says so in English and German; a machine with a similar name is not one",()=>{
 for(const row of fixture.fitness){
  if(!("origin" in row))continue;
  const got=healthUnfitV1({origin:row.origin as string,freeBytes:row.freeBytes??undefined,loadPerCore:row.loadPerCore??undefined}),coordinator="reason" in row;
  expect([row.id,got?.en.includes("coordinator")??false,got?.de.includes("Koordinator")??false]).toEqual([row.id,coordinator,coordinator]);
 }
});

test("a merge of a refused job makes no row and leaves the job uncovered, while a compile error at exit 75 is recorded",()=>{
 const job={id:"tests:Cargo.toml:x",family:"tests",workspace:"Cargo.toml",crates:["a","b"]},revision={id:"L10",atMs:10000,landings:10};
 const merge=(errors:[string,{message:string}][],built:string[])=>healthMergeV1({before:[],covered:{},revision,outcomes:[{job,state:"done",seconds:1,code:75,errors:new Map(errors),built:new Set(built),fault:disk}],landings,graph});
 expect(merge([],["a"])).toEqual({rows:[],covered:{}});
 expect(merge([["b",{message:"E0425"}]],["a"]).rows.map(row=>[row.crate,row.status])).toEqual([["b","broken"]]);
});

test("a refused job is yielded with its reason, makes no broken or blocked crate, ticket or blame, stops the round after repeated refusals, is taken again at most blockAfter times and never blocks another machine",async()=>{
 const store:HealthRecordV1[]=[],notices:string[]=[],ran:HealthRunRequestV1[]=[];let at=1_000_000,tickets=0;
 const ports=world(store,{notices,ran,at:()=>at,tickets:()=>tickets++});
 const first=await round(store,ports);
 expect(first.state).toBe("waiting");expect(ran.length).toBe(policy.failures.blockAfter);
 expect(store[0]!.jobs.map(job=>[job.state,job.code,job.failures])).toEqual(Array(3).fill(["yielded",75,1]));
 expect(store[0]!.rows).toEqual([]);expect(store[0]!.covered).toEqual({});expect(store[0]!.counts).toEqual({ok:0,broken:0,blocked:0});expect(tickets).toBe(0);
 expect(notices.some(line=>line.includes("no verdict"))).toBe(true);expect(notices.some(line=>line.includes("kein Urteil"))).toBe(true);
 expect(notices.some(line=>line.includes("DEAD ROUND"))).toBe(false);
 for(let again=0;again<20;again++){at+=policy.failures.retryPauseSeconds*1000+1;await round(store,ports);}
 expect(ran.length).toBe(4*policy.failures.blockAfter);
 const other:HealthRunRequestV1[]=[];
 await round(store,world(store,{origin:"m02",ran:other,at:()=>at,run:()=>({code:0,stdout:"",stderr:""})}),"m02");
 expect(other.length).toBe(4);
});

test("a job every fit machine refused is not judged: the fleet status names it with its reason in both languages and calls nothing broken",async()=>{
 const store:HealthRecordV1[]=[];
 await round(store,world(store));
 const section=healthSectionV1(store,1_000_000)!;
 expect(validateHealthDocumentV1("Section",section)).toEqual([]);
 expect(section.rows).toEqual([]);expect(section.counts).toEqual({ok:0,broken:0,blocked:0});expect(section.jobs).toMatchObject({failed:0,yielded:3});
 expect(section.notJudged.map(job=>job.machines)).toEqual([1,1,1]);
 expect(healthFormatV1(section,"en").some(line=>line.includes("not judged")&&line.includes("8.0 GiB needed"))).toBe(true);
 expect(healthFormatV1(section,"de").some(line=>line.includes("nicht beurteilt"))).toBe(true);
});

test("an unfit machine claims nothing, says why in both languages, withdraws its verdicts without a compiler message and claims again once fit",async()=>{
 const store:HealthRecordV1[]=[],notices:string[]=[],ran:HealthRunRequestV1[]=[];
 await round(store,world(store,{run:()=>({code:2,stdout:"",stderr:"error: lock file out of date"})}));
 expect(store[0]!.rows.length).toBeGreaterThan(0);
 let unfit:HealthUnfitV1|undefined=healthUnfitV1({freeBytes:1,loadPerCore:undefined});
 const ports=world(store,{notices,ran,unfit:()=>unfit});
 expect((await round(store,ports)).state).toBe("unfit");
 expect(ran).toEqual([]);expect(store[0]!.jobs).toEqual([]);expect(store[0]!.rows).toEqual([]);expect(store[0]!.unfit?.code).toBe("disk");
 expect(notices.some(line=>line.includes("takes no jobs"))).toBe(true);expect(notices.some(line=>line.includes("übernimmt keine Aufträge"))).toBe(true);
 const section=healthSectionV1(store,1_000_000)!;
 expect(validateHealthDocumentV1("Section",section)).toEqual([]);
 expect(healthFormatV1(section,"de").some(line=>line.includes("m01")&&line.includes("GiB"))).toBe(true);
 unfit=undefined;
 await round(store,ports);
 expect(ran.length).toBeGreaterThan(0);expect(store[0]!.unfit).toBeUndefined();
});

test("a job that fails because a package cannot be resolved is yielded like exit 75: three times per revision and machine, a stop after three in a row, no crate broken",async()=>{
 const store:HealthRecordV1[]=[],ran:HealthRunRequestV1[]=[];let at=1_000_000;
 const ports=world(store,{ran,at:()=>at,run:()=>({code:2,stdout:"",stderr:"Generated source producer assets-build failed with 1: error: Cannot find package 'jsdom' from '/s/builder.ts'"})});
 expect((await round(store,ports)).state).toBe("waiting");
 expect(ran.length).toBe(policy.failures.blockAfter);
 for(let again=0;again<20;again++){at+=policy.failures.retryPauseSeconds*1000+1;await round(store,ports);}
 expect(ran.length).toBe(4*policy.failures.blockAfter);
 expect(store[0]!.jobs.map(job=>job.state)).toEqual(Array(4).fill("yielded"));
 expect(store[0]!.rows).toEqual([]);
});

test("records of machines that judged a refusal are read as yielded, and the section agrees with the Python model about what is not judged and what failed",()=>{
 const records=fixture.records.map(row=>({version:1,origin:row.origin,atMs:5,revision:{id:"L1",atMs:1,landings:1},startedAtMs:1,planned:5,...row.unfit?{unfit:{code:"disk",en:"a",de:"b"}}:{},
  jobs:row.jobs.map(([id,state,code,fault])=>({id:id as string,family:"tests",state,crates:2,seconds:1,code,atMs:5,...fault===null?{}:{fault,failures:3,digest:"d",untilMs:9}})),covered:{},counts:{ok:0,broken:0,blocked:0},
  rows:row.jobs.filter(([,state])=>state==="failed"||state==="blocked").map(([,, ,fault])=>({crate:"(cargo)",family:"tests",workspace:"Cargo.toml",status:"broken",firstError:{message:fault as string},sinceMs:1,sinceRevision:"L1"}))} as HealthRecordV1));
 const clean=healthRecordJudgedV1(records[0]!);
 expect(clean.rows).toEqual([]);expect(clean.counts).toEqual({ok:0,broken:0,blocked:0});expect(clean.jobs.every(job=>job.state==="yielded")).toBe(true);
 expect(validateHealthDocumentV1("Record",clean)).toEqual([]);
 expect(healthRecordJudgedV1(clean)).toBe(clean);
 const section=healthSectionV1(records,10)!,model=oracle();
 expect(section.notJudged.map(job=>[job.id,job.machines])).toEqual(fixture.notJudged as never);
 expect(model.notJudged).toEqual(fixture.notJudged as never);
 expect(model.failed).toEqual(fixture.failed);
 expect(section.jobs.failed).toBe(fixture.failed.length);
 expect(section.rows.map(row=>row.firstError!.message)).toEqual(["lock file out of date"]);
});
