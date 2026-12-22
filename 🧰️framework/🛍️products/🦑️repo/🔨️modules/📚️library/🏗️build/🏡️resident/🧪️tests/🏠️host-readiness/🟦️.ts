import {describe,expect,test} from "bun:test";
import {execFileSync,spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {requirementV1,verifyExpressionV1} from "../../🔐️consent/🔏️identity/🟨️.mjs";
import {machineDirectoryV1} from "../../🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {hostDigestV1,hostPathsV1,type HostStepV1} from "../../🔐️consent/🏠️host/🟨️.mjs";
import {hostReadinessV1,hostStateV1,networkVolumeOfV1,type HostDecisionInputV1,type HostRecordV1} from "../../🔐️consent/🏠️host/🚦️readiness/🟦️.ts";
import schema from "../../🔐️consent/🏠️host/🚦️readiness/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),darwin=process.platform==="darwin",python=spawnSync("python3",["--version"]).status===0;
const SHA1="84f9e57968275d63f0a76da460bebeafbfe8efb2",ENTRY=join(here,"..","..","🔐️consent","🔏️identity","📜️script.ts");
const typed=(record:HostRecordV1):Record<string,unknown>=>Object.fromEntries(Object.entries({state:record.state,cause:record.cause,reason:record.reason,required:record.required,grant:record.grant,pending:record.pending,unknown:record.unknown}).filter(([,value])=>value!==undefined));

/** 🏠️ A fake home for a scenario: a recorded signing identity, and for `host` or `stale` an installed host whose digest is the wanted one or another; the fake tools answer like `security`, `xcrun` and `codesign` and remember what they signed. */
function fakeHome(kind:string,compiler:boolean){
 const home=mkdtempSync(join(tmpdir(),"host-readiness-")),signing=machineDirectoryV1(home),keychain=join(signing,"semio-signing.keychain-db"),paths=hostPathsV1(home),requirement=requirementV1("host",SHA1),signed=new Set<string>();
 mkdirSync(signing,{recursive:true});writeFileSync(keychain,"");writeFileSync(join(signing,"keychain.pass"),"pass\n");
 writeFileSync(join(signing,"identity.json"),JSON.stringify({version:2,sha1:SHA1,subject:"semio code signing test",keychain,notAfter:"never",createdAtMs:1}));
 if(kind!=="empty"){
  mkdirSync(dirname(paths.executable),{recursive:true});mkdirSync(dirname(paths.digest),{recursive:true});
  writeFileSync(paths.executable,"#!/bin/sh\n");chmodSync(paths.executable,0o755);writeFileSync(paths.digest,`${kind==="host"?hostDigestV1(requirement):"0".repeat(16)}\n`);signed.add(paths.app);
 }
 const run=(file:string,args:string[])=>{
  if(file==="security")return{status:0,output:args[0]==="find-identity"?`1) ${SHA1.toUpperCase()} "semio code signing test"`:""};
  if(file==="xcrun"&&args[0]==="--find")return{status:compiler?0:1,output:compiler?`/usr/bin/${args[1]}`:"xcrun: error: unable to find utility"};
  if(file==="xcrun"){writeFileSync(args[args.indexOf("-o")+1]!,"#!/bin/sh\n");return{status:0,output:""};}
  if(file==="codesign"&&args[0]==="-d")return{status:0,output:signed.has(args.at(-1)!)?`designated => ${requirement.slice("designated => ".length)}\n`:"code object is not signed at all"};
  if(file==="codesign"&&args.includes("--sign")){signed.add(args.at(-1)!);signed.add(paths.app);return{status:0,output:""};}
  if(file==="codesign")return{status:0,output:""};
  return{status:1,output:`unexpected tool ${file}`};
 };
 return{home,run,paths,dispose:()=>rmSync(home,{recursive:true,force:true})};
}

describe("fleet host readiness: decision",()=>{
 test("every decision vector holds, each record matches the schema and speaks English and German",()=>{
  for(const row of vectors.decisions){
   const record=hostStateV1({...row.input,home:vectors.home} as HostDecisionInputV1);
   expect([row.name,typed(record)]).toEqual([row.name,row.expected]);
   expect([row.name,validateJsonSchemaSubset(schema.definitions.Record,record,schema)]).toEqual([row.name,[]]);
   expect(record.en.length*record.de.length).toBeGreaterThan(0);
  }
 });
 test("a pending grant names the binary and exactly the pending entries, in the words of System Settings",()=>{
  const row=vectors.decisions.find(entry=>entry.expected.pending?.length===2)!,record=hostStateV1({...row.input,home:vectors.home} as HostDecisionInputV1),executable=hostPathsV1(vectors.home).executable;
  for(const [language,section,entries] of [["en","Files & Folders",["Documents Folder","Network Volumes"]],["de","Dateien & Ordner",["Ordner „Dokumente“","Netzwerkvolumes"]]] as const){
   expect(record[language]).toContain(executable);expect(record[language]).toContain(section);
   for(const entry of entries)expect(record[language]).toContain(entry);
  }
  const hub=hostStateV1({...vectors.decisions.find(entry=>entry.name.startsWith("Documents refused"))!.input,network:false,home:vectors.home} as HostDecisionInputV1);
  expect([hub.en.includes("Network Volumes"),hub.de.includes("Netzwerkvolumes")]).toEqual([false,false]);
 });
 test("a network volume is told from the mount table",()=>{
  for(const row of vectors.mounts)expect([row.name,networkVolumeOfV1(row.path,row.table)]).toEqual([row.name,row.network]);
 });
 test.skipIf(!python)("the Python oracle holds every vector",()=>{
  const out=spawnSync("python3",["-I",join(here,"🐍️.py"),"check"],{encoding:"utf8"});
  expect([out.status,out.stderr.slice(-300)]).toEqual([0,expect.stringContaining("OK")]);
 });
});

describe("fleet host readiness: scenarios of a fake home",()=>{
 test("a fake home without a host builds it, a good host is kept, no compiler is missing with the reason; one progress line per step",async()=>{
  for(const row of vectors.scenarios){
   const fake=fakeHome(row.home,row.compiler),steps:HostStepV1[]=[];
   try{
    const record=await hostReadinessV1({home:fake.home,platform:"darwin",environment:{},run:fake.run,root:join(fake.home,"Documents","semio"),progress:step=>{steps.push(step);},responsible:async()=>undefined});
    expect([row.name,record.state,record.cause]).toEqual([row.name,row.expected.state,(row.expected as {cause?:string}).cause]);
    if("reasonContains" in row.expected)expect(record.reason).toContain(row.expected.reasonContains);
    const expected:Record<string,HostStepV1[]>={built:["identity","check","compiler","compile","sign","install","grant"],present:["identity","check","grant"],missing:["identity","check","compiler"]};
    expect([row.name,steps]).toEqual([row.name,expected[row.expected.state]!]);
    if(record.state!=="missing")expect([record.app,record.required,record.grant,record.unknown]).toEqual([fake.paths.app,["documents-folder"],"unknown","not-under-host"]);
   }finally{fake.dispose();}
  }
 });
 test("off macOS the entry answers not-applicable without running a tool",async()=>{
  for(const platform of["linux","win32"]){
   const record=await hostReadinessV1({home:"/nowhere",platform,environment:{},run:()=>{throw Error("no tool may run");},responsible:async()=>{throw Error("no probe may run");}});
   expect(typed(record)).toEqual({state:"not-applicable",cause:"platform"});
  }
 });
 test("under the host the checkout and the store are probed, a held network volume is a pending grant",async()=>{
  const fake=fakeHome("host",true),probed:string[]=[];
  try{
   const record=await hostReadinessV1({home:fake.home,platform:"darwin",environment:{SEMIO_FLEET_STORE_ROOT:"/Volumes/semio-store"},run:fake.run,root:join(fake.home,"Documents","semio"),responsible:async()=>fake.paths.executable,documents:async root=>{probed.push(root);return{state:"ok"};},mounts:()=>vectors.mounts[0]!.table,storeAccess:async store=>{probed.push(store);return"waiting-for-consent";}});
   expect(typed(record)).toEqual({state:"grant-pending",required:["documents-folder","network-volumes"],grant:"pending",pending:["network-volumes"]});
   expect(probed.sort()).toEqual([join(fake.home,"Documents","semio"),"/Volumes/semio-store"].sort());
  }finally{fake.dispose();}
 });
});

describe("fleet host readiness: the stage entry on this Mac",()=>{
 test.skipIf(!darwin)("the entry builds the host in a temporary HOME, codesign proves the requirement, a second run reports present",()=>{
  const home=mkdtempSync(join(tmpdir(),"host-entry-"));
  try{
   const runEntry=()=>spawnSync(process.execPath,[ENTRY,"ensure"],{encoding:"utf8",env:{PATH:process.env.PATH,HOME:home,SEMIO_WORKSPACE_ROOT:home},timeout:120_000});
   const first=runEntry(),record=JSON.parse(first.stdout.trim().split("\n").at(-1)!) as HostRecordV1;
   expect([first.status,record.state]).toEqual([0,"built"]);
   expect(first.stdout.split("\n").filter(line=>line.startsWith(schema.definitions.Policy.const.prefix)).length).toBe(7);
   expect(record.app).toBe(hostPathsV1(home).app);
   execFileSync("codesign",["--verify","--strict","--deep",`-R=${verifyExpressionV1(requirementV1("host",record.identity!))}`,record.app!],{stdio:"ignore"});
   const second=runEntry(),again=JSON.parse(second.stdout.trim().split("\n").at(-1)!) as HostRecordV1;
   expect([second.status,again.state,again.identity]).toEqual([0,"present",record.identity]);
  }finally{rmSync(home,{recursive:true,force:true});}
 },240_000);
});
