/** 📸️ The native snapshot runs off the event loop and the heal watcher asks for a digest only while this host may heal: vector rows checked against an independent Python model. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {roleClosureV1} from "../../../../../../../../🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts";
import {createGreenHealV1,type GreenHealPortsV1} from "../../../🩹️green-heal/🟦️.ts";
import {createReadyNativeScanV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),scratch:string[]=[];
const temp=()=>{const directory=mkdtempSync(join(tmpdir(),"ready-snapshot-"));scratch.push(directory);return directory;};
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});
const put=(root:string,relative:string,content:string)=>{const file=join(root,...relative.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,content);};

async function looks(){
 const out:{treeCalls:number;action:string}[]=[];
 for(const row of vectors.looks){
  let calls=0,now=1_000_000,action="";
  const ports:GreenHealPortsV1={origin:"g1-server",signal:new AbortController().signal,now:()=>now,store:()=>temp(),tree:async()=>{calls++;return"digest";},
   observe:async()=>({fleet:row.fleet,contracts:{contract:"a".repeat(64)},triple:"triple",compatible:row.compatible}),
   eligible:()=>row.eligible?{ok:true}:{ok:false,reason:"not this host"},flight:{read:()=>undefined,write:()=>{},clear:()=>{}},report:()=>undefined,say:()=>{}};
  const watcher=createGreenHealV1(ports);
  for(let turn=0;turn<row.looks;turn++,now+=1000)action=(await watcher.tick(true))!.action;
  await watcher.stop();
  out.push({treeCalls:calls,action});
 }
 return out;
}

test("the snapshot of every step and the digest calls of the watcher equal the vectors and the independent Python model",async()=>{
 const root=temp(),scan=createReadyNativeScanV1({root}),steps=[];
 for(const[relative,content]of Object.entries(vectors.tree))put(root,relative,content);
 for(const step of vectors.steps){
  for(const[relative,content]of Object.entries(step.write as Record<string,string>))put(root,relative,content);
  for(const relative of step.delete)rmSync(join(root,...relative.split("/")));
  const seen=await scan.refresh(vectors.extra);
  expect(scan.latest()).toBe(seen);
  steps.push({step,seen});
 }
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const oracle=JSON.parse(python.stdout) as {steps:{paths:string[];hashes:Record<string,string>}[];looks:unknown[]};
 steps.forEach(({step,seen},index)=>{
  const listed=new Set([...vectors.extra,...oracle.steps[index]!.paths]);
  expect(Object.fromEntries([...seen.hashes].filter(([file])=>listed.has(file))),step.name).toEqual(oracle.steps[index]!.hashes);
 });
 const watched=await looks();
 expect(watched).toEqual(vectors.looks.map(row=>row.expected));
 expect(oracle.looks).toEqual(watched);
 expect(steps[0]!.seen.inputs.paths).toEqual(oracle.steps[0]!.paths);
});

test("a look at a large tree never stalls the event loop past the bound",async()=>{
 const root=temp(),{files,tickMilliseconds,maximumLateMilliseconds}=vectors.loop;
 for(let index=0;index<files;index++){const directory=join(root,"🧰️framework","🔨️modules",`m${index%200}`);if(index<200)mkdirSync(directory,{recursive:true});writeFileSync(join(directory,`f${index}.rs`),`fn f${index}(){}`);}
 const scan=createReadyNativeScanV1({root});
 let before=performance.now(),latest=0,ticks=0;
 const timer=setInterval(()=>{const now=performance.now();latest=Math.max(latest,now-before-tickMilliseconds);before=now;ticks++;},tickMilliseconds);
 try{
  const started=performance.now(),first=await scan.refresh([]),again=await scan.refresh([]);
  latest=Math.max(latest,performance.now()-before-tickMilliseconds);
  console.log(JSON.stringify({files,lookMilliseconds:Math.round(performance.now()-started),ticks,worstLateMilliseconds:Math.round(latest)}));
  expect(first.hashes.size).toBe(files);
  expect(again.hashes.size).toBe(files);
  expect(latest).toBeLessThanOrEqual(maximumLateMilliseconds);
 }finally{clearInterval(timer);}
},180_000);

test("cancelling ends the thread and rejects what waits",async()=>{
 const controller=new AbortController(),scan=createReadyNativeScanV1({root:temp(),signal:controller.signal});
 const waiting=scan.refresh([]);
 controller.abort(new Error("cancelled"));
 await expect(waiting).rejects.toThrow("cancelled");
 await expect(scan.refresh([])).rejects.toThrow("cancelled");
 expect(scan.latest()).toBeUndefined();
});

test("a sealed code snapshot of the role carries the thread file",async()=>{
 const root=path("../../../../../../../../../../../../");
 const closure=await roleClosureV1(root,[path("../🟦️.ts").slice(root.length)],[".json"]);
 expect(closure.holes).toEqual([]);
 expect(closure.files.some(file=>file.endsWith("📸️snapshot/🧵️thread/🟦️.ts"))).toBe(true);
});
