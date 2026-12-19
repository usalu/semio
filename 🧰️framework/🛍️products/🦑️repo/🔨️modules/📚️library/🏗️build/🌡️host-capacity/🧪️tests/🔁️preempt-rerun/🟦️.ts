/** 🔁️ Contract: a build invocation that the gate preempted to break a memory hold-and-wait runs again at once (its finished units are cached), a bounded number of times; every other error and every success passes through untouched.
 * @see ../../🟦️.ts (`rerunPreemptedV1`, `withBuildCapacityV1`) */
import {expect,test} from "bun:test";
import {PREEMPTED_ATTEMPTS_FACTOR_V1,PREEMPTED_PROGRESS_MILLISECONDS_V1,PREEMPTED_RERUNS_V1,rerunPreemptedV1} from "../../🟦️.ts";
import {createScriptTerminationGuardV1,reprieveScriptProcessTerminationsV1,useScriptProcessClockV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {createVirtualScriptProcessClockV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🧪️tests/🕰️virtual/🟦️.ts";

const preempted=()=>Object.assign(Error("preempted"),{code:"capacity-preempted"});

test("a preempted attempt runs again until it completes and says so in the chosen language",async()=>{
 for(const [language,text] of [["en_US.UTF-8","running again after preemption (2/5)"],["de_DE.UTF-8","erneut gestartet (2/5)"]] as const){
  const lines:string[]=[],seen:number[]=[];
  const result=await rerunPreemptedV1(async number=>{seen.push(number);if(number<2)throw preempted();return "built";},{write:line=>lines.push(line),environment:{LANG:language}});
  expect(result).toBe("built");expect(seen).toEqual([0,1,2]);expect(lines).toHaveLength(2);expect(lines[1]).toContain(text);
 }
});

test("the reruns are bounded: the preemption is raised after the last one",async()=>{
 let attempts=0;
 await expect(rerunPreemptedV1(async()=>{attempts++;throw preempted();},{write:()=>undefined,environment:{LANG:"en_US.UTF-8"}})).rejects.toThrow("preempted");
 expect(attempts).toBe(PREEMPTED_RERUNS_V1+1);
 attempts=0;
 await expect(rerunPreemptedV1(async()=>{attempts++;throw preempted();},{write:()=>undefined,reruns:0})).rejects.toThrow("preempted");
 expect(attempts).toBe(1);
});

test("any other error and a success are never repeated",async()=>{
 let attempts=0;
 await expect(rerunPreemptedV1(async()=>{attempts++;throw Error("compile failed");},{write:()=>undefined})).rejects.toThrow("compile failed");
 expect(attempts).toBe(1);
 expect(await rerunPreemptedV1(async()=>{attempts++;return 7;},{write:()=>undefined})).toBe(7);
 expect(attempts).toBe(2);
});

test("a preempted attempt that ran for the grace is progress: it is free until the attempt ceiling, a quick one is not",async()=>{
 const slow=PREEMPTED_PROGRESS_MILLISECONDS_V1,vector=[
  {name:"all quick",durations:[1,1,1,1,1,1,1,1],reruns:2,attempts:3,raised:true},
  {name:"progress is free",durations:[slow,slow,slow,1],reruns:1,attempts:4,raised:false},
  {name:"progress then quick",durations:[slow,slow,1,1,1,1],reruns:1,attempts:4,raised:true},
  {name:"progress has a ceiling",durations:Array(100).fill(slow),reruns:2,attempts:2*PREEMPTED_ATTEMPTS_FACTOR_V1+1,raised:true},
 ];
 for(const row of vector){
  let clock=0,attempts=0;
  const outcome=await rerunPreemptedV1(async number=>{attempts++;clock+=row.durations[number]!;if(number<row.durations.length-1&&row.name!=="progress is free"||row.name==="progress is free"&&number<3)throw preempted();return "built";},{write:()=>undefined,reruns:row.reruns,now:()=>clock,reprieve:()=>0}).catch(error=>error as Error);
  expect(attempts,row.name).toBe(row.attempts);expect(outcome instanceof Error,row.name).toBe(row.raised);
 }
});

test("the rerun cancels the grace exit the preempting signal armed, and a later signal arms a new one",async()=>{
 const clock=createVirtualScriptProcessClockV1(),restore=useScriptProcessClockV1(clock),exits:number[]=[];
 try{
  const guard=createScriptTerminationGuardV1({exit:code=>{exits.push(code);},notice:()=>undefined,languages:()=>["en"],graceMilliseconds:10000});
  guard("SIGTERM",143);
  const result=await rerunPreemptedV1(async number=>{if(number===0)throw preempted();await clock.advance(11000);return "built";},{write:()=>undefined});
  expect(result).toBe("built");expect(exits).toEqual([]);
  guard("SIGTERM",143);await clock.advance(10000);expect(exits).toEqual([143]);
  expect(reprieveScriptProcessTerminationsV1()).toBe(0);
 }finally{restore();}
});
