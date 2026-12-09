/** ⏸️ Contract: a pause must prove effective (the swap-out rate falls to half or less within pauseJudgeTicks ticks), else it is ended and not repeated for a backoff proportional to the churn; the TypeScript judge equals the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,judgeWardenPauseV1} from "../../🟦️.ts";
import cases from "./🔣️.json";

test("the judge equals the oracle and the stored expectation, and the backoff grows with the churn",()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 const oracle=JSON.parse(done.stdout.toString()) as readonly unknown[];
 cases.cases.forEach((entry,index)=>{
  const result=judgeWardenPauseV1(HOST_WARDEN_POLICY_V1,{churnAtPause:entry.churnAtPause,ticksSincePause:entry.ticksSincePause},entry.churnNow);
  expect(result,entry.name).toEqual(oracle[index] as never);
  expect(entry.expect,entry.name).toEqual(oracle[index] as never);
 });
 const slow=judgeWardenPauseV1(HOST_WARDEN_POLICY_V1,{churnAtPause:400,ticksSincePause:5},600),fast=judgeWardenPauseV1(HOST_WARDEN_POLICY_V1,{churnAtPause:158,ticksSincePause:3},158);
 expect(slow.backoffMilliseconds).toBeGreaterThan(fast.backoffMilliseconds);
});
