/** 🧵️ Law: a dangling import whose importer and target the stage does not touch and that dangles the same way on the live tree is named and passes as `live-red`; every other one, and a fault of the live read, fails the landing.
 * @see ../../🔬️gates/🧵️dangling/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1} from "../../🔬️gates/🟦️.ts";
import type {LandDanglingV1} from "../../🔬️gates/🧵️dangling/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

test("the fixture follows its schema and the independent oracle agrees with it",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const {landDanglingSplitV1}=await import("../../🔬️gates/🧵️dangling/🟦️.ts");
 const split=landDanglingSplitV1([row.row as LandDanglingV1],row.staged,()=>{if(row.live==="fault")throw Error("unreadable");return row.live as readonly {specifier:string;path?:string}[];});
 expect([split.caused.length,split.liveRed.length]).toEqual(row.verdict==="caused"?[1,0]:[0,1]);
});

const landing=async(live:Readonly<Record<string,string>>,written:Readonly<Record<string,string>>,language:"en"|"de"="en",deleted:readonly string[]=[])=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-live-dangling-")),notices:string[]=[];
 try{
  for(const [tree,files] of [["live",live],["overlay",{...live,...written}]] as const)for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(scratch,tree,path)),{recursive:true});writeFileSync(join(scratch,tree,path),text);}
  for(const path of deleted)rmSync(join(scratch,"overlay",path));
  const changeset:LandChangesetV1={stage:{version:1,id:"live",lane:"T1",title:"live",bases:{},deletes:[...deleted]},entries:[...Object.keys(written).map(path=>({path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"})),...deleted.map(path=>({path,op:"delete" as const,base:"1".repeat(64),after:null,area:"none"}))],bytes:new Map(Object.entries(written).map(([path,text])=>[path,new TextEncoder().encode(text)]))};
  const policy=readLandPolicyV1(),limits={...policy,overlay:{...policy.overlay,roots:["lib"]},gates:{...policy.gates,affected:false}};
  const rows=await landRunGatesV1({root:join(scratch,"live"),overlay:join(scratch,"overlay"),cacheDirectory:join(scratch,"cache"),changeset,language,bench:false},{typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),notice:line=>{notices.push(line);},now:()=>0},limits);
  return {rows,row:rows.find(row=>row.id==="dangling-imports")!,notices};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};
const reader=(name:string,file:string)=>"import "+name+" from \"./"+file+"\" with {type:\"json\"};\n";
const live={"lib/own.json":"{}","lib/peer.ts":reader("own","own.json")+reader("data","data.json")+"export const a=[own,data];\n"};

test("a peer's import of an unpublished JSON is named as live-red and does not end the landing",async()=>{
 for(const [language,words] of [["en","dangles the same way on the live tree"],["de","hängt auf dem Live-Stand"]] as const){
  const {rows,row,notices}=await landing(live,{"lib/own.json":"{\"a\":1}"},language);
  expect(row).toMatchObject({status:"passed",verdict:"live-red"});
  expect(row.detail).toHaveLength(1);
  expect(row.detail[0]).toContain("lib/peer.ts");
  expect(row.detail[0]).toContain("./data.json");
  expect(row.detail[0]).toContain(words);
  expect(notices).toContain(row.detail[0]!);
  expect(rows.filter(found=>found.status==="failed")).toEqual([]);
 }
},60_000);

test("an import the stage itself breaks fails and is blamed on its file",async()=>{
 const {row}=await landing({"lib/a.ts":"export const a=1;\n"},{"lib/a.ts":"import \"./gone.ts\";\n"});
 expect(row).toMatchObject({status:"failed",verdict:"caused",blame:["lib/a.ts"]});
},60_000);

test("a target the stage deletes is caused, beside a live-red line that stays in the row however many failures precede it",async()=>{
 const gone=Object.fromEntries(Array.from({length:25},(_,at)=>["lib/user"+at+".ts","import \"./dead.ts\";\n"]));
 const {row}=await landing({...live,...gone,"lib/dead.ts":"export {};\n"},{"lib/own.json":"{\"a\":1}"},"en",["lib/dead.ts"]);
 expect(row).toMatchObject({status:"failed",verdict:"caused"});
 expect(row.blame).toHaveLength(25);
 expect(row.detail.filter(line=>line.includes("./dead.ts"))).toHaveLength(20);
 expect(row.detail.at(-1)).toContain("dangles the same way on the live tree");
},60_000);
