/** 🪜️ Contract: the readiness launcher never refuses a small worker for ever: transient low memory and a warden hold wait, a worker whose memory stays below the learned need starts degraded with one job once the wait is over. The verdicts equal the independent Python oracle.
 * @see ../../🟦️.ts
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readyMemoryAdmissionV1} from "../../🟦️.ts";
import vectors from "./🔣️.json";

test("the admission verdicts of every row equal the Python oracle and the stored verdict",()=>{
 const python=testPythonV1()??Bun.which("python3")??"python3",done=Bun.spawnSync([python,"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))]);
 expect(done.exitCode,new TextDecoder().decode(done.stderr)).toBe(0);
 const oracle=JSON.parse(new TextDecoder().decode(done.stdout)) as string[];
 vectors.rows.forEach((row,index)=>{
  const verdict=readyMemoryAdmissionV1({ok:row.ok,heldByWarden:row.held,availableMegabytes:row.available,floorMegabytes:row.floor,needMegabytes:row.need,lowMilliseconds:row.lowMilliseconds}).verdict;
  expect<string>(verdict,row.name).toBe(row.verdict);expect(oracle[index],row.name).toBe(row.verdict);
 });
});
