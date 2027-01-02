/** ⏳️ Contract: a hold lasts when the warden held for 80 % of the last 30 minutes, whatever the gaps; what it did not see counts as free; the record survives a restart of the warden and costs it nothing when it cannot be written. Equal to an independent Python reading that counts single seconds.
 * @see ../🟦️.ts */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1} from "../../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../../🧪️tests/🎛️policy/🟦️.ts";
import {createLastingHoldV1,lastingHoldOfV1,LASTING_HOLD_POLICY_V1 as P,noteLastingHoldV1,readLastingHoldV1,type LastingHoldV1} from "../🟦️.ts";

const BEGIN=1_800_000_000_000,valid=new Ajv({strict:false}).compile(schema.definitions.Record);
/** 👀️ Looks every three seconds for so many minutes; `hold` answers by the second since the beginning. */
const looks=(minutes:number,hold:(second:number)=>boolean,step=3)=>Array.from({length:minutes*60/step+1},(_,index)=>[BEGIN+index*step*1000,hold(index*step)] as const);
const follow=(row:readonly (readonly [number,boolean])[])=>{let record:LastingHoldV1|undefined;return row.map(([at,hold])=>{record=noteLastingHoldV1(record,hold,at);return lastingHoldOfV1(record,at);});};
const cases={
 "held all the time":looks(40,()=>true),
 "98 % with gaps of seconds, as on g1-m16":looks(60,second=>second%300>=6),
 "86 % with gaps of a quarter of a minute, as on g1-m21":looks(60,second=>second%129>=18),
 "25 % in many short stretches, as on g1-m07":looks(60,second=>second%56<14),
 "held for an hour, then free":looks(80,second=>second<3600),
 "never":looks(35,()=>false),
 "the warden stood still for twenty minutes":looks(70,()=>true).filter(([at])=>{const second=(at-BEGIN)/1000;return second<1800||second>3000;}),
};

test("a hold lasts by its share of the last half hour, not by being unbroken, and equals the reading by single seconds",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🧬️schema/🔣️.json")],{input:JSON.stringify(Object.values(cases)),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 expect(Object.values(cases).map(row=>follow(row).map(({lasts,heldMinutes})=>[lasts,heldMinutes]))).toEqual(JSON.parse(run.stdout));
 const end=Object.fromEntries(Object.entries(cases).map(([name,row])=>[name,follow(row).at(-1)!.lasts]));
 expect(end).toEqual({"held all the time":true,"98 % with gaps of seconds, as on g1-m16":true,"86 % with gaps of a quarter of a minute, as on g1-m21":true,"25 % in many short stretches, as on g1-m07":false,"held for an hour, then free":false,"never":false,"the warden stood still for twenty minutes":false});
});

test("it begins to last only after 24 held minutes, and an old, future or missing record never lasts",()=>{
 const row=follow(cases["held all the time"]),first=row.findIndex(({lasts})=>lasts);expect(first*3).toBeGreaterThanOrEqual(24*60);expect(first*3).toBeLessThan(25*60);
 let record:LastingHoldV1|undefined;for(const[at,hold]of cases["held all the time"])record=noteLastingHoldV1(record,hold,at);
 expect(lastingHoldOfV1(record,record!.atMs+P.staleMilliseconds).lasts).toBe(true);for(const at of [record!.atMs+P.staleMilliseconds+1,record!.atMs-1])expect(lastingHoldOfV1(record,at).lasts).toBe(false);expect(lastingHoldOfV1(undefined,BEGIN)).toEqual({lasts:false,heldMinutes:0,minutes:P.minutes});
});

test("the record survives a restart of the warden, stays small and valid, and a broken or unwritable file costs nothing",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lasting-"));
 try{
  let keeper=createLastingHoldV1(directory);for(const[at,hold]of cases["held all the time"]){if(at===BEGIN+1200000)keeper=createLastingHoldV1(directory);keeper.note(hold,at);}
  const record=readLastingHoldV1(directory)!,text=readFileSync(join(directory,P.file),"utf8");expect(lastingHoldOfV1(record,record.atMs).lasts).toBe(true);expect(valid(record),JSON.stringify(valid.errors)).toBe(true);expect(record.held.length).toBeLessThanOrEqual(P.minutes);expect(text.length).toBeLessThan(1024);
  for(const broken of ["","{","{\"version\":2}","{\"version\":1,\"atMs\":1,\"held\":[[1]]}"]){writeFileSync(join(directory,P.file),broken);expect(readLastingHoldV1(directory)).toBeUndefined();}
  const nowhere=createLastingHoldV1(join(directory,"not-there"));expect(()=>nowhere.note(true,BEGIN)).not.toThrow();expect(existsSync(join(directory,"not-there"))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the loop of the warden notes its own word: a machine under pressure for 40 minutes lasts, a calm one never does, and the state beside it keeps its shape",async()=>{
 for(const pressure of ["warn","normal"] as const){
  const directory=mkdtempSync(join(tmpdir(),"lasting-loop-")),host:HostWardenHostV1={totalMegabytes:16384,availableMegabytes:6000,swapUsedMegabytes:500,swapOutMegabytesPerSecond:0,compressedMegabytes:1000,pressure,swapFreeMegabytes:1000,swapVolumeFreeMegabytes:50000};let clock=BEGIN;
  try{
   await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,maxTicks:1200,code:"lasting",workspaces:["/work/semio"],grants:()=>[],waiters:()=>[],policy:{...HOST_WARDEN_POLICY_V1,idleMilliseconds:36_000_000},ports:{directory,now:()=>clock,write:()=>undefined,mode:()=>"observe",signal:()=>undefined,table:async()=>[],sample:async()=>host,sleep:async(milliseconds:number)=>{clock+=Math.max(2000,milliseconds);await Bun.sleep(0);}}} as never);
   const state=JSON.parse(readFileSync(join(directory,HOST_WARDEN_POLICY_V1.stateFile),"utf8"));expect([state.hold,"held" in state]).toEqual([pressure==="warn",false]);
   const verdict=lastingHoldOfV1(readLastingHoldV1(directory),clock);expect({pressure,lasts:verdict.lasts}).toEqual({pressure,lasts:pressure==="warn"});
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);
