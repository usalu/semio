import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "../🧪️names.json" with {type:"json"};
import {resolveWorkerNameV1,workerNamesTextV1} from "../🟦️.ts";

test("worker names match the neutral cases and independent Python resolver",()=>{
 const python=testPythonV1();
 if(!python)throw Error("Python 3 required for the independent oracle");
 const result=Bun.spawnSync([python,"-I",fileURLToPath(new URL("../🐍️names.py",import.meta.url))],{stdin:Buffer.from(JSON.stringify(cases))});
 expect(result.exitCode).toBe(0);
 const oracle=JSON.parse(result.stdout.toString());
 for(const [index,row] of cases.entries()){expect(resolveWorkerNameV1(row.requested,row.known),row.id).toBe(row.resolved);expect(oracle[index],row.id).toBe(row.resolved);}
 expect(workerNamesTextV1(["g1-m03","g1-m12"],"en")).toBe("Known workers: g1-m03, g1-m12");
 expect(workerNamesTextV1(["g1-m03"],"de")).toBe("Bekannte Rechner: g1-m03");
});
