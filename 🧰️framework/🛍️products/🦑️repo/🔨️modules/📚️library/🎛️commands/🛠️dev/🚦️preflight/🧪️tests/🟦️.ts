import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {preflightLinesV1,preflightPortsV1,preflightV1,type PreflightPortsV1} from "../🟦️.ts";
import {preflightGateV1} from "../🚪️gate/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Files=Readonly<Record<string,string|Readonly<{lines:number}>>>;
type Case=Readonly<{stop:string;name:string;check:"catalog"|"storage"|"graph"|"size"|"source"|"typescript";files?:Files;live?:Files;page?:string;says?:string;expected:readonly (readonly string[])[];withheld?:readonly Readonly<{pluginId:string;descriptor:number;host:number}>[];storage?:Readonly<{freeMegabytes:number;hostFreeMegabytes:number;stageMegabytes:readonly number[];batchMegabytes:readonly number[]}>}>;
const MEGABYTE=1048576;
const write=(root:string,files:Files)=>{for(const [name,content] of Object.entries(files)){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),typeof content==="string"?content:Array.from({length:content.lines},(_,at)=>`pub const X${at}:u8=1;`).join("\n")+"\n");}};
const ports=(one:Case):PreflightPortsV1=>({
 withheld:async()=>one.withheld??[],
 storage:async()=>one.storage===undefined?undefined:{image:"image",freeBytes:one.storage.freeMegabytes*MEGABYTE,hostFreeBytes:one.storage.hostFreeMegabytes*MEGABYTE,stages:one.storage.stageMegabytes.map((megabytes,at)=>({stage:`stage ${at}`,growthBytes:megabytes*MEGABYTE})),batchBytes:one.storage.batchMegabytes.map(megabytes=>megabytes*MEGABYTE)},
 entries:async()=>["a/Cargo.toml"],
 pages:async root=>one.page===undefined?[]:[{entry:join(root,one.page),target:"browser" as const}],
 link:preflightPortsV1.link,
 lockStatus:async()=>({status:"current"}),
 lockStatic:()=>false,
});

for(const one of corpus.cases as unknown as readonly Case[]){
 test(`${one.stop} ${one.name}`,async()=>{
  const folder=mkdtempSync(join(tmpdir(),"semio-preflight-")),live=join(folder,"live"),cut=join(folder,"cut");
  try{
   mkdirSync(live,{recursive:true});write(live,one.live??one.files??{});
   if(one.live!==undefined)write(cut,one.files!);
   const report=await preflightV1(live,{variant:"draw",renderer:"react",profile:"prototype",...one.live===undefined?{}:{cut}},ports(one),()=>{},[one.check]);
   expect(report.findings.map(row=>[row.check,row.code,row.severity,row.subject.replace(/^.*\/semio-preflight-[^/]+\/live\//u,"")])).toEqual(one.expected as string[][]);
   for(const language of ["en","de"] as const){
    const lines=preflightLinesV1(report,language).join("\n");
    expect(lines).toContain(language==="en"?"Playground check draw":"Playground-Prüfung draw");
    if(one.says!==undefined)expect(lines).toContain(one.says);
   }
  }finally{rmSync(folder,{recursive:true,force:true});}
 },60000);
}

test("a check that cannot run is reported and the others still run",async()=>{
 const report=await preflightV1(tmpdir(),{variant:"draw",renderer:"react",profile:"prototype"},{...ports({} as Case),withheld:async()=>{throw Error("registry unreadable");}},()=>{},["catalog","storage"]);
 expect(report.findings.map(row=>[row.check,row.code,row.severity])).toEqual([["catalog","failed","refuse"],["storage","unmeasured","warn"]]);
});

test("the gate stops a start on a refusal, answers --check with a status and lets other commands through",async()=>{
 const one=(corpus.cases as unknown as readonly Case[]).find(row=>row.stop==="23:51")!,quiet={...ports(one),entries:async()=>[],storage:async()=>({image:"image",freeBytes:2**40,hostFreeBytes:2**40,stages:[{stage:"s",growthBytes:1}],batchBytes:[1]})};
 const root=mkdtempSync(join(tmpdir(),"semio-preflight-gate-")),args=["dev","playground","draw","react","prototype"],run=(list:string[],held:PreflightPortsV1)=>preflightGateV1(root,list,{SEMIO_LANGUAGE:"en"},()=>{},held);
 try{
  expect(await run(args,quiet)).toBeUndefined();
  expect(await run([...args,"--serve-existing"],quiet)).toBe(1);
  expect(await run(args,{...quiet,withheld:async()=>[{pluginId:"invalid",reason:"descriptor unavailable"}]})).toBe(1);
  expect(await run([...args,"--check"],quiet)).toBe(1);
  expect(await run(args,{...quiet,withheld:async()=>[]})).toBeUndefined();
  expect(await run([...args,"--check"],{...quiet,withheld:async()=>[]})).toBe(0);
  expect(await run(["dev","storybook"],quiet)).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("a workspace lock that lags its manifests is named before anything is sealed, a current one is not",async()=>{
 const folder=mkdtempSync(join(tmpdir(),"semio-preflight-locks-"));
 try{
  mkdirSync(join(folder,"a"),{recursive:true});writeFileSync(join(folder,"a","Cargo.toml"),"[package]\nname=\"a\"\n");writeFileSync(join(folder,"a","Cargo.lock"),"");writeFileSync(join(folder,"Cargo.toml"),"[workspace]\n");writeFileSync(join(folder,"Cargo.lock"),"");
  const asked:string[]=[],found=await preflightV1(folder,{variant:"draw",renderer:"react",profile:"prototype"},{...ports({} as Case),lockStatus:async manifest=>{asked.push(manifest);return {status:manifest===join(folder,"a","Cargo.toml")?"stale":"current"};}},()=>{},["locks"]);
  expect(asked.sort()).toEqual([join(folder,"Cargo.toml"),join(folder,"a","Cargo.toml")].sort());
  expect(found.findings).toEqual([{check:"locks",code:"stale",severity:"warn",subject:"a/Cargo.lock"}]);
  expect(preflightLinesV1(found,"de")[1]).toContain("a/Cargo.lock");expect(preflightLinesV1(found,"en")[1]).toContain("a/Cargo.lock");
 }finally{rmSync(folder,{recursive:true,force:true});}
});
