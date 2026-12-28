/** 🛰️ Contract: the fleet-only placement and the lending allowance equal the shared vectors and an independent Python reference; lending adds exactly one token to a real job pool and takes exactly one back.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {closeSync,constants,mkdtempSync,openSync,readdirSync,readSync,rmSync,writeSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {lendJobTokenV1,lentAllowanceV1,placeFleetOnlyV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const place=async(offers:readonly Readonly<{result?:string;declined?:string}>[])=>{
 let clock=0,offered=0,lent=0,returned=0;const waits:number[]=[];
 const answer=await placeFleetOnlyV1<string>({unit:"u",offer:async()=>offers[Math.min(offered++,offers.length-1)]!,lend:async()=>{lent++;return async()=>{returned++;};},cancelled:()=>undefined,interrupted:new Promise<void>(()=>{}),wait:async milliseconds=>{waits.push(milliseconds);clock+=milliseconds;},now:()=>clock,report:()=>{}});
 expect([lent,returned]).toEqual([1,1]);
 return{kind:answer.kind,offered,waits};
};

test("every placement case and allowance equals the vectors and the Python reference",async()=>{
 const placement=await Promise.all(vectors.placement.map(row=>place(row.offers))),allowance=vectors.allowance.map(row=>lentAllowanceV1(row));
 for(const[index,row] of vectors.placement.entries())expect(placement[index],row.name).toEqual({kind:row.kind as Awaited<ReturnType<typeof place>>["kind"],offered:row.offered,waits:row.waits});
 for(const[index,row] of vectors.allowance.entries())expect(allowance[index],row.name).toBe(row.allowed);
 const oracle=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url)),fileURLToPath(new URL("../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual({placement,allowance});
});

const eventually=async(check:()=>boolean)=>{const started=Date.now();while(!check()&&Date.now()-started<5000)await new Promise(done=>setTimeout(done,20));return check();};
const pooled=async(body:(pool:Readonly<{root:string;environment:Record<string,string>;tokens:()=>number;put:()=>void;markers:()=>number}>)=>Promise<void>)=>{
 const root=mkdtempSync(join(tmpdir(),"fleet-only-")),path=join(root,"pool");
 try{
  expect(spawnSync("mkfifo",[path]).status).toBe(0);
  const handle=openSync(path,constants.O_RDWR|constants.O_NONBLOCK);let held=0;
  const tokens=():number=>{const bytes=Buffer.alloc(64);try{held+=readSync(handle,bytes);}catch{}for(let index=0;index<held;index++)writeSync(handle,"+");const now=held;held=0;return now;};
  const markers=():number=>{try{return readdirSync(join(root,"offload-lent")).filter(name=>name!=="since").length;}catch{return 0;}};
  try{await body({root,environment:{CARGO_MAKEFLAGS:`-j --jobserver-auth=fifo:${path}`},tokens,put:()=>{writeSync(handle,"+");},markers});}finally{closeSync(handle);}
 }finally{rmSync(root,{recursive:true,force:true});}
};

test.skipIf(process.platform==="win32")("a lent token leaves the pool again on every way out of the lender, SIGKILL included",async()=>{
 for(const row of vectors.exits)await pooled(async pool=>{
  const lender=spawn(process.execPath,[fileURLToPath(new URL("./🪦️lender.ts",import.meta.url)),pool.root,row.way],{env:{...process.env,...pool.environment},stdio:["pipe","pipe","inherit"]});
  const ended=new Promise<void>(done=>lender.on("close",()=>done()));
  try{
  await new Promise(done=>lender.stdout!.once("data",done));
  expect([pool.tokens(),pool.markers()],row.name).toEqual([1,1]);
  if(row.way==="SIGKILL"||row.way==="SIGTERM")lender.kill(row.way);else lender.stdin!.write("go\n");
  await ended;
  expect(await eventually(()=>pool.markers()===0),row.name).toBe(true);
  expect(pool.tokens(),row.name).toBe(0);
  }finally{lender.kill("SIGKILL");}
 });
},60000);

test.skipIf(process.platform==="win32")("a helper whose pipe closes without a word is gone within a second",async()=>{
 await pooled(async pool=>{
  const lender=spawn(process.execPath,[fileURLToPath(new URL("./🪦️lender.ts",import.meta.url)),pool.root,"reclaim"],{env:{...process.env,...pool.environment},stdio:["pipe","pipe","inherit"]});
  const ended=new Promise<number|null>(done=>lender.on("close",done));
  try{
   await new Promise(done=>lender.stdout!.once("data",done));
   lender.stdin!.end();
   expect(await Promise.race([ended,new Promise(done=>setTimeout(done,vectors.silent.maximumMilliseconds,"still running"))])).toBe(vectors.silent.exitCode);
   expect(await eventually(()=>pool.markers()===0)).toBe(true);
   expect(pool.tokens()).toBe(0);
  }finally{lender.kill("SIGKILL");}
 });
},30000);

test.skipIf(process.platform==="win32")("the runs of one machine share one allowance, and nothing is lent without a free slot",async()=>{
 await pooled(async pool=>{
  expect(lendJobTokenV1(pool.environment,{directory:pool.root,freeSlots:0,availableMegabytes:20000})).toBeUndefined();
  for(const row of vectors.machine){
   const held=row.runs.flatMap(count=>Array.from({length:count},()=>lendJobTokenV1(pool.environment,{directory:pool.root,freeSlots:row.freeSlots,availableMegabytes:20000}))).filter(reclaim=>reclaim!==undefined);
   expect([held.length,pool.tokens()],row.name).toEqual([row.lent,row.lent]);
   await Promise.all(held.map(reclaim=>reclaim()));
   expect([pool.tokens(),pool.markers()],row.name).toEqual([0,0]);
  }
 });
},60000);
