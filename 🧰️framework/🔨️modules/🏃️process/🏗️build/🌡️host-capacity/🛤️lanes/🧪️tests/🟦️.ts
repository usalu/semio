/** 🛤️ Contract of the capacity lanes: link and final steps in a protected one-at-a-time high-memory lane, an interactive reserve that background work cannot take, a drain that protects a starved link step, refusal only above an idle machine; equal to the Python model on named and generated asks, bilingual.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {requirePinnedTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {LANE_POLICY_V1,decideLaneV1,describeLaneV1,laneOfV1,type LaneAskV1} from "../🟦️.ts";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url));
const python=(input:unknown):any=>{const result=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify(input),encoding:"utf8",maxBuffer:1<<26});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout);};
const base:LaneAskV1={phase:"compile",interactive:false,needMegabytes:500,wantedMegabytes:800,budgetMegabytes:8000,generalHeldMegabytes:0,highMemoryHeldMegabytes:0,highMemoryRunning:0,interactiveHeldMegabytes:0,runningTotal:0,oldestHighMemoryWaitMilliseconds:0,waitedMilliseconds:0};
const ask=(change:Partial<LaneAskV1>):LaneAskV1=>({...base,...change});

test("the lane follows the phase and the interactive flag",()=>{
 expect(laneOfV1("compile",false)).toBe("general");
 expect(laneOfV1("link",false)).toBe("highMemory");
 expect(laneOfV1("final",false)).toBe("highMemory");
 expect(laneOfV1("link",true)).toBe("interactive");
});

test("the named cases decide as written down",()=>{
 expect(decideLaneV1(ask({}))).toMatchObject({lane:"general",verdict:"admit",reason:"fits",grantMegabytes:800});
 expect(decideLaneV1(ask({generalHeldMegabytes:6200,needMegabytes:600}))).toMatchObject({verdict:"wait",reason:"no-room",roomMegabytes:264});
 expect(decideLaneV1(ask({generalHeldMegabytes:6464,interactive:true,needMegabytes:1000,wantedMegabytes:1000}))).toMatchObject({lane:"interactive",verdict:"admit",grantMegabytes:1000});
 expect(decideLaneV1(ask({phase:"link",needMegabytes:4000,wantedMegabytes:4000}))).toMatchObject({lane:"highMemory",verdict:"admit",grantMegabytes:4000});
 expect(decideLaneV1(ask({phase:"link",needMegabytes:4000,highMemoryRunning:1,highMemoryHeldMegabytes:3000}))).toMatchObject({verdict:"wait",reason:"high-memory-busy"});
 expect(decideLaneV1(ask({oldestHighMemoryWaitMilliseconds:120000}))).toMatchObject({lane:"general",verdict:"wait",reason:"starved-high-memory-drain",retryMilliseconds:15000});
 expect(decideLaneV1(ask({oldestHighMemoryWaitMilliseconds:119999})).verdict).toBe("admit");
 expect(decideLaneV1(ask({interactive:true,oldestHighMemoryWaitMilliseconds:900000})).verdict).toBe("admit");
 expect(decideLaneV1(ask({phase:"link",needMegabytes:7000,generalHeldMegabytes:2000,waitedMilliseconds:600000,runningTotal:0}))).toMatchObject({verdict:"alone",grantMegabytes:7000});
 expect(decideLaneV1(ask({phase:"link",needMegabytes:7000,generalHeldMegabytes:2000,waitedMilliseconds:600000,runningTotal:1})).verdict).toBe("wait");
 expect(decideLaneV1(ask({needMegabytes:8001}))).toMatchObject({verdict:"refuse",reason:"exceeds-budget"});
});

test("the interactive reserve cannot be taken by background work and is still available at full load",()=>{
 const full=ask({generalHeldMegabytes:8000-LANE_POLICY_V1.interactiveReserveMegabytes});
 expect(decideLaneV1({...full,needMegabytes:100}).verdict).toBe("wait");
 expect(decideLaneV1({...full,needMegabytes:LANE_POLICY_V1.interactiveReserveMegabytes,wantedMegabytes:LANE_POLICY_V1.interactiveReserveMegabytes,interactive:true})).toMatchObject({verdict:"admit",grantMegabytes:LANE_POLICY_V1.interactiveReserveMegabytes});
});

test("the decisions equal the Python model on a seeded grid",()=>{
 let seed=1201;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
 const phases=["compile","link","final","test","probe"];
 const grid=Array.from({length:800},()=>ask({phase:phases[next(5)]!,interactive:next(4)===0,needMegabytes:1+next(9000),wantedMegabytes:1+next(12000),budgetMegabytes:next(12000),generalHeldMegabytes:next(9000),highMemoryHeldMegabytes:next(5000),highMemoryRunning:next(3),interactiveHeldMegabytes:next(3000),runningTotal:next(4),oldestHighMemoryWaitMilliseconds:[0,60000,119999,120000,700000][next(5)]!,waitedMilliseconds:[0,15000,599999,600000,900000][next(5)]!}));
 const answer=python({policy:LANE_POLICY_V1,asks:grid});
 grid.forEach((row,index)=>expect(decideLaneV1(row),JSON.stringify(row)).toEqual(answer[index]));
});

test("a refusal means above the idle budget, a high-memory step never runs beside another, a waiting step has an end",()=>{
 let seed=9;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
 for(let index=0;index<2000;index++){
  const row=ask({phase:["compile","link"][next(2)]!,interactive:next(5)===0,needMegabytes:1+next(9000),budgetMegabytes:next(12000),generalHeldMegabytes:next(9000),highMemoryRunning:next(2),runningTotal:next(3),waitedMilliseconds:next(900000)}),decision=decideLaneV1(row);
  expect(decision.verdict==="refuse").toBe(row.needMegabytes>row.budgetMegabytes);
  if(decision.lane==="highMemory"&&decision.verdict==="admit")expect(row.highMemoryRunning).toBeLessThan(LANE_POLICY_V1.highMemoryConcurrent);
  if(decision.verdict==="admit")expect(decision.grantMegabytes).toBeLessThanOrEqual(decision.roomMegabytes);
  if(row.waitedMilliseconds>=LANE_POLICY_V1.aloneMilliseconds&&row.runningTotal===0&&row.needMegabytes<=row.budgetMegabytes)expect(["admit","alone"]).toContain(decision.verdict);
 }
});

test("the texts name the numbers in English and German",()=>{
 const wait=ask({generalHeldMegabytes:7000,needMegabytes:600}),decision=decideLaneV1(wait);
 expect(describeLaneV1("en","cargo",wait,decision)).toBe("cargo: general lane waits for room: needs 600 MB, 0 MB free");
 expect(describeLaneV1("de","cargo",wait,decision)).toBe("cargo: Spur general wartet auf Platz: braucht 600 MB, 0 MB frei");
 const refuse=ask({needMegabytes:9000});
 expect(describeLaneV1("de","x",refuse,decideLaneV1(refuse))).toContain("höchstens 8000 MB");
});
