/** 🫧️ Law test of the swap-leak rule (2026-12-16): the TypeScript rule, the independent Python oracle and the stored expectation of every case agree, and the invariants hold: the stage is never stopped for a leak, only own idle holders are restarted, every finding has an English and a German text.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {SWAP_LEAK_POLICY_V1,decideSwapLeakV1,type SwapLeakHostV1} from "../../🫧️swap-leak/🟦️.ts";
import cases from "./🔣️.json";

const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as readonly unknown[];
})();
const run=(entry:(typeof cases.cases)[number])=>JSON.parse(JSON.stringify(decideSwapLeakV1(SWAP_LEAK_POLICY_V1,entry.host as unknown as SwapLeakHostV1)));

test("the rule equals the independent oracle and the stored expectation, case by case",()=>{
 cases.cases.forEach((entry,index)=>{
  expect(run(entry),entry.name).toEqual(oracle[index] as never);
  expect(oracle[index],`stored expectation of ${entry.name}`).toEqual(entry.expect as never);
 });
});

test("invariants: no stage is stopped, only own idle holders restart, every finding speaks English and German",()=>{
 for(const entry of cases.cases){
  const verdict=decideSwapLeakV1(SWAP_LEAK_POLICY_V1,entry.host as unknown as SwapLeakHostV1);
  expect(verdict.stopStage).toBe(false);
  for(const pid of verdict.restart)expect(entry.host.holders.find(holder=>holder.pid===pid)?.class,entry.name).toBe("own");
  for(const finding of verdict.findings){expect(finding.text.en.length).toBeGreaterThan(0);expect(finding.text.de.length).toBeGreaterThan(0);expect(finding.text.en).not.toContain("{");expect(finding.text.de).not.toContain("{");}
 }
});
