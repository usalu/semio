/** 🔏️ The proof from a sealed snapshot, made the way production makes one: a private workspace holding exactly the captured Source of a small entry, promoted into its own store and started through the snapshot loader. The proof thread must run the sealed Source: an edit of the live thread must not certify itself.
 * @see ../../🛫️run/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {closeSync,copyFileSync,cpSync,mkdirSync,mkdtempSync,openSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve,sep} from "node:path";
import {captureNxAuthorizerSourcesV1} from "../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import {capturedLoaderArgumentsV1} from "../../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import {readSealedLoaderV1,readSealedPointerV1,sealedEntryOfV1} from "../../../🟦️.ts";
import {promoteLiveTreeV1} from "../../../🔁️promoter/🟦️.ts";
import {acquirePartitionGroupV1,releasePartitionPinV1} from "../../../🔀️partition/📌️retention/🟦️.ts";

const scratch=realpathSync(mkdtempSync(join(tmpdir(),"semio-live-exact-sealed-")));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const here=resolve(import.meta.dir,".."),checkout=resolve(import.meta.dir,...Array<string>(10).fill(".."));
const slash=(path:string)=>path.split(sep).join("/");

test("a sealed process proves with its own Source on the thread: exact for the unchanged tree without a promotion, not exact after one file of the closure changed, and a promotion follows",async()=>{
 const door=slash(relative(checkout,join(here,"🧫️probe","🟦️.ts"))),kernel=slash(relative(checkout,join(here,"🧫️probe","🌰️kernel.ts")));
 const copy=(path:string)=>{mkdirSync(dirname(join(scratch,path)),{recursive:true});copyFileSync(join(checkout,path),join(scratch,path));};
 const captured=await captureNxAuthorizerSourcesV1(checkout,door,new AbortController().signal,{installed:true});
 for(const row of captured.manifest.sources)copy(row.path);
 const managers=slash(relative(checkout,resolve(here,"../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers")));
 cpSync(join(checkout,managers),join(scratch,managers),{recursive:true});
 writeFileSync(join(scratch,"package.json"),'{"name":"probe","private":true}');
 copyFileSync(join(scratch,door),join(scratch,kernel));
 const pointers=[];
 for(const entry of[door,kernel]){
  const promoted=await promoteLiveTreeV1(scratch,entry,process.env,()=>{},undefined,{current:true});
  expect(promoted.status,JSON.stringify(promoted.rows)).toBe("promoted");
  pointers.push(readSealedPointerV1(sealedEntryOfV1(scratch,entry))!);
 }
 releasePartitionPinV1(scratch,acquirePartitionGroupV1(scratch,door,[kernel],{version:1,door:pointers[0]!,kernels:pointers.slice(1)}).token);
 const store=sealedEntryOfV1(scratch,door),pointer=pointers[0]!,loader=readSealedLoaderV1(store,pointer)!;
 const run=()=>{
  const snapshot=openSync(store.snapshot(pointer.digest),"r");
  try{
   const child=spawnSync(process.execPath,[...capturedLoaderArgumentsV1(loader,[pointer.digest,"probe",scratch,door,kernel],store.directory)],{cwd:scratch,env:{PATH:process.env.PATH??""},stdio:["ignore","pipe","pipe",snapshot],encoding:"utf8",timeout:120000});
   expect(child.status,child.stderr).toBe(0);
   return JSON.parse(child.stdout.trim().split("\n").at(-1)!);
  }finally{closeSync(snapshot);}
 };
 expect(run()).toEqual({proof:{exact:true},promoted:false,ready:true});
 const thread=slash(relative(checkout,resolve(here,"../🛫️run/🧵️thread/🟦️.ts")));
 expect(captured.manifest.sources.map(row=>row.path)).toContain(thread);
 writeFileSync(join(scratch,thread),'import{parentPort}from"node:worker_threads";parentPort!.postMessage({exact:true});\n');
 expect(run()).toEqual({proof:{exact:false,reason:"source",detail:door},promoted:true,ready:true});
},300_000);
