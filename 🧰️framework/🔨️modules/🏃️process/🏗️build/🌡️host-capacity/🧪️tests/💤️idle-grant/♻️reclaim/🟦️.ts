/** ♻️ Contract: a holder gives its grant back at the heartbeat only when the broker already charges it as idle and no job or compiler ran under it for the childless window; every other grant is kept.
 * @see ./🔣️.json
 * @see ./🐍️.py
 * @see ../../../📏️decision/🟦️.ts `reclaimHostGrantV1` */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy} from "../../📌️policy/🟦️.ts";
import {readHostCapacityPolicyV1,reclaimHostGrantV1} from "../../../📏️decision/🟦️.ts";
import idle from "../🔣️.json";
import fixture from "./🔣️.json";

const now=1_000_000_000,policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),{memory:{idle:_idle,...without}}=buildPolicy.hostCapacity,bare=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:without} as never);
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const oracle=(()=>{const done=Bun.spawnSync([python,"-I",script]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as string[];})();
type Row=(typeof fixture)["cases"][number];
const grantOf=(row:Row):Parameters<typeof reclaimHostGrantV1>[1]=>({...row.grant,...row.lowAgeMilliseconds===null?{}:{lowSinceMs:now-row.lowAgeMilliseconds},...row.childlessAgeMilliseconds===null?{}:{childlessSinceMs:now-row.childlessAgeMilliseconds}}) as never;

test("the cases run under the shipped idle policy",()=>{
 expect(buildPolicy.hostCapacity.memory.idle).toEqual(idle.idle);
});

test("every case is decided as the hand-written answer and the independent Python oracle say",()=>{
 expect(oracle.length).toBe(fixture.cases.length);
 for(const [at,row] of fixture.cases.entries()){
  expect(reclaimHostGrantV1(policy,grantOf(row),now)??"keep",row.name).toBe(row.expected as "idle"|"keep");
  expect(oracle[at],row.name).toBe(row.expected);
  expect(reclaimHostGrantV1(bare,grantOf(row),now)??"keep","without the policy every grant is kept").toBe("keep");
 }
});
