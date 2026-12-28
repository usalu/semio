/** 🥇️ Contract: which failure stays equals the shared vectors, the Python model and the Case schema.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {readyKeptFailureV1} from "../🟦️.ts";
import {READY_DEGRADED_POLICY_V1} from "../../🩹️degraded/🟦️.ts";

const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));

test("every case keeps the failure of the vectors, equal to the Python model",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",here("../🐍️.py"),here("../🧪️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as string[];
 expect(vectors.degradingCodes).toEqual([...READY_DEGRADED_POLICY_V1.codes]);
 vectors.cases.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.Case,row,schema),row.name).toEqual([]);
  const kept=readyKeptFailureV1({...row,order:vectors.order,degradingCodes:vectors.degradingCodes});
  expect(kept,row.name).toBe(row.kept==="previous"?row.previous:row.next);expect(model[index],row.name).toBe(row.kept);
 });
});
