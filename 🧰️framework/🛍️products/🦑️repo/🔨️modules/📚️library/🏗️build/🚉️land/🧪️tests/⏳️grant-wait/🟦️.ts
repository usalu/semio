/** ⏳️ Contract: the test files of one gate wait for capacity together, as one queue, under one deadline. The answer of the gate for every case equals the independent Python reading (the old 120 s bound of one file is not a limit any more: a wait of 386 s with the deadline far away is still alive), and the policy the gate reads carries the rule it is judged by in both host languages.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {landGrantWaitV1,type LandGrantRuleV1} from "../../⏳️grant-wait/🟦️.ts";
import vectors from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),vectorFile=fileURLToPath(new URL("./🔣️.json",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle,vectorFile]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Record<string,unknown>[];})();

test("the capacity wait of a gate answers exactly as the independent reading for every case",()=>{
 const rule={...policy.gates.grantWait,...vectors.rule};
 expect(vectors.cases).toHaveLength(expected.length);
 for(const [at,row] of vectors.cases.entries()){
  const {name,...input}=row as typeof row&{name:string},answer=landGrantWaitV1(rule,input as never);
  expect({name,...answer},name).toEqual({name,...expected[at]} as never);
 }
});

test("the policy of the gate sets no deadline, asks the fleet only after a while, and names the wait and admission lines of both languages",()=>{
 const rule=policy.gates.grantWait;
 expect(Object.keys(rule)).not.toContain("deadlineMilliseconds");expect(rule.progressMilliseconds).toBeLessThan(rule.offloadAfterMilliseconds);
 expect(rule.waiting.some(marker=>"[capacity] waiting 3s for test-file: swap is crowded".includes(marker))).toBe(true);
 expect(rule.waiting.some(marker=>"[capacity] wartet seit 3 s auf test-file: Swap ist überlastet".includes(marker))).toBe(true);
 expect(rule.admitted.some(marker=>"[capacity] zugelassen test-file: 1 Job(s)".includes(marker))).toBe(true);
 expect(rule.repeated.some(marker=>"[capacity] wartet seit 9 s auf test-file: x, seit der letzten Zeile unverändert".includes(marker))).toBe(true);
});

test("without a deadline a wait of any length is never spent: the gate is admitted or cancelled, and says where it stands",()=>{
 const rule:LandGrantRuleV1={...policy.gates.grantWait},hours=(count:number)=>count*3600000;
 const answer=landGrantWaitV1(rule,{finishedMs:hours(100),waitingSinceMs:0,nowMs:hours(50),offloaded:true,progressedAtMs:0});
 expect(answer.expired).toBe(false);expect(answer.remainingMs).toBe(Number.POSITIVE_INFINITY);expect(answer.waitedMs).toBe(hours(150));expect(answer.progress).toBe(true);
 expect(landGrantWaitV1({...rule,deadlineMilliseconds:hours(1)},{finishedMs:hours(2),nowMs:0,offloaded:true}).expired).toBe(true);
});
