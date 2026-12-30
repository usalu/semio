/** 💤️ Contract: on a volume below the reserve of the store the full passes rest longer and longer while they free nothing; whatever can go is still found within the minute of the bounded pass, a falling volume and a nearly full one are answered at once or within a minute. The rule equals the vectors and an independent Python model; the tick of the guard is driven with a clock, a volume and a collector of its own.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,beforeEach,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {casEnforceTickV1,resetCasGuardsV1} from "../../🚦️guard/🟦️.ts";
import {casRestAfterPassV1,casRestsV1,type CasRestV1} from "../🟦️.ts";

const here=join(import.meta.dir,".."),roots:string[]=[],GI=2**30,totalBytes=245_107_195_904;
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
beforeEach(()=>resetCasGuardsV1());

/** 🕹️ Ticks the guard over a throwaway store: `free` gives the volume of a tick, `ripe` the bytes that can go from a tick on; every full and every bounded pass is written down with its tick. */
async function drive(ticks:number,free:(tick:number)=>number,ripe:(tick:number)=>number=()=>0):Promise<Readonly<{full:number[];bounded:number[];freed:{tick:number;bytes:number}[]}>>{
 const root=mkdtempSync(join(tmpdir(),"fruitless-rest-"));roots.push(root);
 const full:number[]=[],bounded:number[]=[],freed:{tick:number;bytes:number}[]=[];let tick=0,taken=0;
 const start=1_800_000_000_000,sweeper=async(options:Readonly<{unreferencedStepBytes?:number}>)=>{
  (options.unreferencedStepBytes===Number.POSITIVE_INFINITY?full:bounded).push(tick);
  const bytes=Math.max(0,ripe(tick)-taken);taken+=bytes;if(bytes>0)freed.push({tick,bytes});
  return{status:"collected",freedBytes:bytes,evicted:0,partial:false,usedBytes:0};
 };
 for(;tick<ticks;tick++)await casEnforceTickV1({root,policy:CAS_POLICY_V1,now:()=>start+tick*CAS_POLICY_V1.enforceTickMilliseconds,partition:()=>({partition:"/",totalBytes,freeBytes:free(tick),role:"worker"}),sweeper} as never);
 return{full,bounded,freed};
}

test("the ticks at which a pass runs equal the vectors and the Python model",()=>{
 const model=spawnSync("python3",["-I",join(here,"🐍️.py"),join(here,"🧬️schema","🔣️.json"),join(here,"🧪️vectors.json")],{encoding:"utf8"}),valid=new Ajv({strict:false}).compile(schema.definitions.Rest);
 expect(model.status,model.stderr).toBe(0);
 const played=JSON.parse(model.stdout) as unknown[];
 vectors.cases.forEach((row,index)=>{
  const passes:number[]=[];let rest:CasRestV1|undefined;
  for(let tick=0;tick<row.ticks;tick++){
   const freeBytes=row.volume.filter(step=>step.tick<=tick).at(-1)!.free,facts={nowMs:tick*vectors.tickMilliseconds,freeBytes,reserveBytes:vectors.reserve},bytes=("freed" in row?row.freed??[]:[]).filter(step=>step.tick===tick).reduce((sum,step)=>sum+step.bytes,0);
   if(freeBytes>=vectors.reserve){rest=undefined;continue;}
   if(casRestsV1(rest,facts)){if(casRestAfterPassV1(undefined,bytes,facts)===undefined)rest=undefined;continue;}
   passes.push(tick);rest=casRestAfterPassV1(rest,bytes,facts);
   if(rest!==undefined)expect(valid(rest),row.name).toBe(true);
  }
  expect(passes,row.name).toEqual(row.passes);
  expect<unknown>(passes,row.name).toEqual(played[index]);
 });
});

test("ten minutes on a short volume with nothing to free: a handful of full passes instead of forty, and the bounded pass goes on every minute",async()=>{
 const {full,bounded}=await drive(20,()=>14*GI);
 expect(new Set(full).size).toBe(4);expect(full.length).toBeLessThanOrEqual(8);
 expect(bounded.length).toBeGreaterThanOrEqual(6);
 expect(Math.max(...[...full,...bounded].sort((a,b)=>a-b).map((tick,index,all)=>index===0?0:tick-all[index-1]!))).toBeLessThanOrEqual(2);
});

test("a real shortage is answered as quickly as before when there is something to free: at once at the start, within the minute of the bounded pass during a long rest, and then without a pause",async()=>{
 expect((await drive(1,()=>14*GI,()=>3*GI)).freed).toEqual([{tick:0,bytes:3*GI}]);
 resetCasGuardsV1();
 const late=await drive(130,()=>14*GI,tick=>tick>=121?6*GI:tick>=120?3*GI:0);
 expect(late.full.filter(tick=>tick>60&&tick<120).length).toBeLessThanOrEqual(4);
 expect(late.freed[0]!.tick).toBeLessThanOrEqual(122);
 expect(late.freed.reduce((sum,row)=>sum+row.bytes,0)).toBe(6*GI);
 expect(late.freed.at(-1)!.tick).toBeLessThanOrEqual(123);
});

test("a volume that loses a step gets a full pass at that tick, and a nearly full one never waits longer than a minute",async()=>{
 const falling=await drive(160,tick=>tick<150?14*GI:12.9*GI);
 expect(falling.full).toContain(150);
 resetCasGuardsV1();
 const nearly=[...new Set((await drive(40,()=>2*GI)).full)];
 expect(Math.max(...nearly.map((tick,index)=>index===0?0:tick-nearly[index-1]!))*CAS_POLICY_V1.enforceTickMilliseconds).toBeLessThanOrEqual(60_000);
});

test("a volume that has its reserve is treated as before: no full pass, and a later shortage begins with one at once",async()=>{
 const {full,bounded}=await drive(30,tick=>tick<20?40*GI:14*GI);
 expect(full.filter(tick=>tick<20)).toEqual([]);expect(bounded.filter(tick=>tick<20)).toHaveLength(10);
 expect(full).toContain(20);
});
