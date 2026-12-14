/** 🚧️ Contract: a job that fails is remembered per source digest: identical faults pause it for growing times and block it after `blockAfter`, a changed digest or a different fault starts again, admission refusals never count, and a blocked job is neither done nor healthy. The pause arithmetic is checked by an independent Python model.
 * @see ../../🚧️failures/🟦️.ts */
import {expect,test} from "bun:test";
import policy from "../../🔣️.json" with {type:"json"};
import {healthDigestV1,healthFailureHeldV1,healthFailureLatestV1,healthFailureNextV1,healthFaultKeyV1,healthFaultRetryableV1} from "../../🚧️failures/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const rules=policy.failures,cause="Cargo runs only through the native repo binary repository:command failed with exit code 1";
const row=(memory:ReturnType<typeof healthFailureNextV1>,atMs:number)=>({id:"tests:Cargo.toml:e0129c8c",family:"tests",state:memory.state,crates:24,seconds:3,code:1,atMs,failures:memory.failures,digest:memory.digest,untilMs:memory.untilMs,fault:memory.fault});

test("identical faults on one digest pause for growing times, then block; the numbers of a fault do not make it another fault",()=>{
 let previous:ReturnType<typeof row>|undefined,now=1_000_000;const states:string[]=[],pauses:number[]=[];
 for(let attempt=1;attempt<=5;attempt++){
  const memory=healthFailureNextV1(previous,{fault:cause+" (waited "+attempt*7+" s)",digest:"a",nowMs:now},rules);
  states.push(memory.state);pauses.push((memory.untilMs-now)/1000);previous=row(memory,now);now=memory.untilMs+1;
 }
 expect(states).toEqual(["failed","failed","blocked","blocked","blocked"]);
 expect(pauses.slice(0,2)).toEqual([300,600]);expect(pauses.slice(2)).toEqual([rules.blockedSeconds,rules.blockedSeconds,rules.blockedSeconds]);
 const python=testPythonV1();expect(python,"python3 is required for the independent model").toBeTruthy();
 const model=`import json\ni,f,m=${rules.initialPauseSeconds},${rules.factorBasisPoints},${rules.maximumPauseSeconds}\nprint(json.dumps([min(m,round(i*(f/10000)**(n-1))) for n in range(1,9)]))`;
 const ran=Bun.spawnSync([python!,"-I","-c",model]);expect(ran.exitCode,ran.stderr.toString()).toBe(0);
 const expected=JSON.parse(ran.stdout.toString()) as number[];
 let held:ReturnType<typeof row>|undefined;const mine:number[]=[];
 for(let n=1;n<=8;n++){const memory=healthFailureNextV1(held&&{...held,failures:n-1},{fault:"x",digest:"a",nowMs:0},{...rules,blockAfter:99});mine.push(memory.untilMs/1000);held=row(memory,0);}
 expect(mine).toEqual(expected);
});

test("a changed digest, a different fault or an admission refusal does not count towards blocked",()=>{
 const first=healthFailureNextV1(undefined,{fault:cause,digest:"a",nowMs:0},rules),second=healthFailureNextV1(row(first,0),{fault:cause,digest:"a",nowMs:1},rules);
 expect(second.failures).toBe(2);
 expect(healthFailureNextV1(row(second,1),{fault:cause,digest:"b",nowMs:2},rules).failures).toBe(1);
 expect(healthFailureNextV1(row(second,1),{fault:"error[E0432]: unresolved import",digest:"a",nowMs:2},rules).failures).toBe(1);
 for(const fault of ["admission-tempfail: Capacity gate refused","command needs at least 19200 MB of free memory, but","the check did not get going: it waited 900 s for capacity or locks and compiled only 0 s of 2400 s"]){
  expect(healthFaultRetryableV1(fault,rules),fault).toBe(true);
  const memory=healthFailureNextV1(row(second,1),{fault,digest:"a",nowMs:2},rules);
  expect(memory).toMatchObject({state:"failed",failures:2,retryable:true});expect(memory.untilMs).toBe(2+rules.retryPauseSeconds*1000);
 }
 expect(healthFaultRetryableV1(cause,rules)).toBe(false);
 expect(healthFaultKeyV1("Waited 12 s,  of 40 MB")).toBe(healthFaultKeyV1("waited 99 s, of 7 MB"));
});

test("a paused or blocked job is held until its time or a changed digest, and never counts as done",()=>{
 const blocked=row(healthFailureNextV1({...row(healthFailureNextV1(undefined,{fault:cause,digest:"a",nowMs:0},rules),0),failures:2},{fault:cause,digest:"a",nowMs:10},rules),10);
 expect(blocked.state).toBe("blocked");
 expect(healthFailureHeldV1(blocked,20,()=>"a")).toBe(true);
 expect(healthFailureHeldV1(blocked,20,()=>"b")).toBe(false);
 expect(healthFailureHeldV1(blocked,blocked.untilMs+1,()=>"a")).toBe(false);
 expect(healthFailureHeldV1({...blocked,state:"done"},20,()=>"a")).toBe(false);
 expect(healthFailureHeldV1(undefined,20,()=>"a")).toBe(false);
 let read=0;healthFailureHeldV1({...blocked,state:"done"},20,()=>{read++;return"a";});expect(read).toBe(0);
 const latest=healthFailureLatestV1([{jobs:[{...blocked,atMs:5,state:"failed"}]},{jobs:[blocked]}]);
 expect(latest.get(blocked.id)!.state).toBe("blocked");
 expect(healthDigestV1(["a","b"])).not.toBe(healthDigestV1(["ab"]));
});
