/** 📌️ Contract: a plan pinned to the build infrastructure it started with seals in bounded rounds however often that infrastructure changes meanwhile; the edit is deferred to the next read, every other path is followed as before. The oracles are `node:path` (what lies below a root), a simulated clock (how often the tree moves per round) and the unpinned run of the same world (it needs the volatile fallback).
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {isAbsolute,join,relative,sep} from "node:path";
import {createPlanPinV1,planPinDeferredTextV1,planPinRootsV1} from "../🟦️.ts";
import {settleInventoryRoundsV1} from "../../🔁️inventory-rounds/🟦️.ts";
import * as observation from "../../../../👁️observation/🟨️.mjs";
import holdFixture from "./🔣️hold.json" with {type:"json"};

const ROOT=join(sep,"work","repo","build"),limits={repairRounds:4,volatileRounds:3,inventoryRounds:4};

test("plan pin borrows only unchanged checks and matches the SQLite selection",async()=>{
 using db=new Database(":memory:");
 const oracle=db.query("select value from json_each(?1) where value not in (select value from json_each(?2)) order by key");
 for(const item of holdFixture.cases){
  const pin=createPlanPinV1([ROOT]),all=new Map([...new Set(item.rows)].map(id=>[id,{kind:"file",path:join(item.pinned.includes(id)?ROOT:join(ROOT,"..","source"),id)}]));
  for(const id of item.held)expect(await pin.hold([all.get(id)!],async()=>true)).toBe(true);
  const input=Object.freeze(item.rows.map(id=>all.get(id)!));let checked:readonly unknown[]|undefined;
  expect(await pin.hold(input,async rows=>{checked=rows;return true;})).toBe(true);
  const expected=(oracle.all(JSON.stringify(item.rows),JSON.stringify(item.held)) as {value:string}[]).map(row=>all.get(row.value));
  expect(expected).toEqual(item.expected.map(id=>all.get(id)));
  expect(checked??[]).toEqual(expected);
  expect(checked===input).toBe(item.sameArray);
 }
});

test("rejected and cancelled proofs never pin their rows",async()=>{
 const pin=createPlanPinV1([ROOT]),row={kind:"file",path:join(ROOT,"a")},abort=new AbortController(),cause=Error("cancelled");
 expect(await pin.hold([row],async()=>false)).toBe(false);
 await expect(pin.hold([row],async()=>{abort.abort(cause);abort.signal.throwIfAborted();return true;})).rejects.toBe(cause);
 let calls=0;expect(await pin.hold([row],async()=>{calls++;return true;})).toBe(true);expect(calls).toBe(1);
 expect(await pin.hold([row],async()=>{throw Error("pinned row was checked");})).toBe(true);
});

test("the pinned paths are exactly the ones below a root, as node:path counts them",()=>{
 const pin=createPlanPinV1([ROOT]);
 for(const path of [ROOT,join(ROOT,"a.ts"),join(ROOT,"deep","b","c.mjs"),join(sep,"work","repo","build-other","x"),join(sep,"work","repo","src","x"),join(ROOT,"..","build2","y"),"relative/path.ts"]){
  const distance=relative(ROOT,path),below=isAbsolute(path)&&distance!==""&&!distance.startsWith("..")&&!isAbsolute(distance);
  expect(pin.pinned(path),path).toBe(below);
 }
});

test("the roots are the library directories above the asking module",()=>{
 expect(planPinRootsV1(join(ROOT,"graph","load"),2)).toEqual([ROOT]);
});

test("a pinned row keeps the verdict it first got for the plan, an unpinned row is checked every time, a refused row is checked again",async()=>{
 const pin=createPlanPinV1([ROOT]),infra={kind:"file",path:join(ROOT,"a.ts")},other={kind:"file",path:join(sep,"work","repo","src","b.ts")};
 const probed:unknown[][]=[];let verdict=true;
 const probe=async(rows:readonly unknown[])=>{probed.push([...rows]);return verdict;};
 expect(await pin.hold([infra,other],probe)).toBe(true);
 verdict=false;
 expect(await pin.hold([infra,other],probe)).toBe(false);
 expect(probed.map(rows=>rows.length)).toEqual([2,1]);
 expect(probed[1]).toEqual([other]);
 verdict=true;
 expect(await pin.hold([infra],probe)).toBe(true);
 expect(probed.length).toBe(2);
 const replaced={kind:"file",path:infra.path};
 expect(await pin.hold([replaced],probe)).toBe(true);
 expect(probed.length).toBe(3);
});

test("a plan that sees the build infrastructure change every round seals in exactly the round the move schedule predicts, within the round limits and never later than the unpinned plan (which may be refused where the pinned one seals)",async()=>{
 for(const period of Array.from({length:14},(_,at)=>at+1)){
  const run=async(pinned:boolean)=>{
   const infra=Array.from({length:6},(_,at)=>join(ROOT,"module-"+at+".ts")),pin=createPlanPinV1([ROOT]);
   let tick=0,rounds=0;const moved=new Set<string>();
   const ports={
    attempt:async(round:number,volatile:ReadonlySet<string>)=>{
     rounds=round;tick+=1;
     const fresh=infra.filter((_,at)=>(tick+at)%period===0&&!volatile.has(join(ROOT,"module-"+at+".ts").slice(0)));
     for(const path of fresh)moved.add(path);
     if(fresh.length>0)throw Object.assign(Error("moved"),{code:"BUILD_MEMBERSHIP_CHANGED",paths:fresh});
     return "sealed";
    },
    follow:(error:unknown)=>({membership:true,paths:(error as {paths:string[]}).paths}),
    forget:(paths:readonly string[])=>paths.map(path=>"owner:"+path),
    limits,orNothing:false,lenient:true,...(pinned?{pinned:pin.pinned}:{}),
   };
   const outcome=await settleInventoryRoundsV1(ports);
   return {rounds,outcome,moved};
  };
  const pinned=await run(true),loose=await run(false).then(done=>({...done,refused:false}),()=>({rounds:Infinity,outcome:{value:undefined},moved:new Set<string>(),refused:true}));
  expect(pinned.outcome.value,"period "+period).toBe("sealed");
  const firstMove=Array.from({length:6},(_,at)=>(period-at%period)%period||period),expected=Array.from({length:firstMove.length+2},(_,at)=>at+1).find(round=>!firstMove.includes(round))!;
  expect(pinned.rounds,"period "+period).toBe(expected);
  expect(pinned.rounds,"period "+period).toBeLessThanOrEqual(2*limits.inventoryRounds);
  expect(pinned.moved.size,"period "+period).toBe(firstMove.filter(round=>round<expected).length);
  expect(pinned.outcome.volatile.paths.every(path=>path.startsWith(ROOT+sep))).toBe(true);
  expect(loose.refused||loose.outcome.value==="sealed").toBe(true);
  expect(pinned.rounds).toBeLessThanOrEqual(loose.rounds);
 }
});

test("a path outside the pinned root is followed as before",async()=>{
 const pin=createPlanPinV1([ROOT]),source=join(sep,"work","repo","src","a.ts");let attempts=0;
 const outcome=await settleInventoryRoundsV1({
  attempt:async(_round,volatile)=>{attempts++;if(attempts<3&&!volatile.has(source))throw Object.assign(Error("moved"),{code:"BUILD_MEMBERSHIP_CHANGED",paths:[source]});return "sealed";},
  follow:error=>({membership:true,paths:(error as {paths:string[]}).paths}),forget:paths=>paths.map(path=>"owner:"+path),limits,orNothing:false,pinned:pin.pinned,
 });
 expect(attempts).toBe(3);expect(outcome.volatile.paths).toEqual([]);
});

test("the deferral line names the paths in English and German",()=>{
 const text=planPinDeferredTextV1([join(ROOT,"a.ts"),join(ROOT,"b.ts")],3,ROOT);
 expect(text.en).toContain("2 file(s)");expect(text.en).toContain("a.ts, b.ts");expect(text.en).toContain("3 owner(s)");
 expect(text.de).toContain("2 Datei(en)");expect(text.de).toContain("3 Eigentümer");
});

test("a pinned path read in two states inside one owner no longer keeps the settle round alive; an unpinned one still does",async()=>{
 const root=await mkdtemp(join(tmpdir(),"plan-pin-"));
 try{
  await mkdir(join(root,"build"),{recursive:true});await mkdir(join(root,"src"),{recursive:true});
  const infra=join(root,"build","tooling.txt"),source=join(root,"src","own.txt");
  const flipping=async(path:string,pinned:((path:string)=>boolean)|undefined)=>{
   let flips=0,reads=0;const events:unknown[]=[];await writeFile(path,"0");
   const outcome=await observation.captureObservedSourceInputsV1(()=>observation.settleObservedComputationV1(async()=>{
    reads++;observation.observedFs.readFileSync(path,"utf8");await writeFile(path,"flip"+(++flips));observation.observedFs.readFileSync(path,"utf8");return "sealed";
   },{limit:4,pinned,onRound:event=>{events.push(event);}}),undefined,false).then(captured=>({failed:false,reads,events,captured}),()=>({failed:true,reads,events,captured:undefined}));
   return outcome;
  };
  const loose=await flipping(source,undefined),pinnedInfra=await flipping(infra,path=>path.startsWith(join(root,"build")+sep)),pinnedOther=await flipping(source,path=>path.startsWith(join(root,"build")+sep));
  expect(loose.failed).toBe(true);expect(loose.reads).toBe(4);
  expect(pinnedOther.failed).toBe(true);
  expect(pinnedInfra.failed).toBe(false);expect(pinnedInfra.reads).toBe(1);
 }finally{await rm(root,{recursive:true,force:true});}
});
