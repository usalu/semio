import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import cases from "./🔣️.json" with {type:"json"};
import {createTestFileProgramHoldV1,testFileProgramReportedV1,testFileVerdictKindV1} from "../../🩺️program-end/🟦️.ts";
import {managedTestPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts";

test.each(cases.ends)("$name",end=>{expect(testFileProgramReportedV1(end)).toBe(end.reported);});

test.each(cases.holds)("$name",({steps})=>{
 let now=0;
 const hold=createTestFileProgramHoldV1(()=>now);
 for(const step of steps){now=step.atSeconds*1000;hold.record(step.fault);expect(hold.held()).toBe(step.heldSeconds);}
});

test.each(cases.verdicts)("$name",({result,kind,faulted})=>{expect(testFileVerdictKindV1(result)).toMatchObject({kind,faulted});});

test("the Python oracle agrees with the vectors",()=>{
 const ran=spawnSync(managedTestPythonV1(),[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});
 expect(ran.stdout+ran.stderr).toContain(" 0 disagreement(s)");
 expect(ran.status).toBe(0);
});
