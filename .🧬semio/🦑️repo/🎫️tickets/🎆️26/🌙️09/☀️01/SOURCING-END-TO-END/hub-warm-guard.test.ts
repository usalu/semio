import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import vectors from "./hub-warm-guard-vectors.json" with {type:"json"};
import {eligibleV1,executeV1,hasNativeProducerV1} from "./hub-warm-guard-policy.ts";

test("closed custody vectors agree with independent SQLite",()=>{const db=new Database(":memory:");try{for(const row of vectors.cases){const flags=[row.birthMatches,row.treeMatches,row.markerMatches,row.logStable,row.nativeProducer,row.stageOwned,row.stageInodeStable,row.listenerAbsent,row.laneMatches,row.holdValid],sql=Boolean(db.query("select ? = 6078 and ? = 6077 and ? and ? and ? and ? and ? and ? and ? and ? and ? and ?").values(row.ownerPid,row.supervisorPid,...flags.map(Number))[0]![0]);expect(eligibleV1(row)).toBe(row.expect);expect(eligibleV1(row)).toBe(sql);}}finally{db.close();}});

test("hold is acquired before action and every race refuses the signal",async()=>{const ok=vectors.cases[0]!;for(const failed of [undefined,"listenerAbsent","treeMatches","stageInodeStable","holdValid"]){let reads=0,signals=0,holds=0;const outcome=await executeV1({observe:async()=>{reads++;return reads<2?ok:{...ok,...failed?{[failed]:false}:{}}},hold:async()=>{holds++;return true},signal:()=>{signals++}});expect(outcome).toBe(failed===undefined);expect(holds).toBe(1);expect(signals).toBe(failed===undefined?1:0);}});

test("failed hold and failed initial evidence do not signal",async()=>{const ok=vectors.cases[0]!;for(const initial of [ok,{...ok,stageOwned:false}]){let signals=0;expect(await executeV1({observe:async()=>initial,hold:async()=>false,signal:()=>{signals++}})).toBe(false);expect(signals).toBe(0);}});

test("native producer requires a matching lane executable followed by a successful completion",()=>{const artifact=(target:string,executable:string)=>JSON.stringify({reason:"compiler-artifact",target:{name:target},executable}),done=(success:boolean)=>JSON.stringify({reason:"build-finished",success}),good=artifact("os-hub","/lane/q369692/release/os-hub"),other=artifact("os-hub","/lane/other/release/os-hub");expect(hasNativeProducerV1([good,done(true)].join("\n"),"/lane/q369692")).toBe(true);for(const data of [[good,done(false)],[other,done(true)],[done(true),good],[artifact("other","/lane/q369692/x"),done(true)]])expect(hasNativeProducerV1(data.join("\n"),"/lane/q369692")).toBe(false);});
