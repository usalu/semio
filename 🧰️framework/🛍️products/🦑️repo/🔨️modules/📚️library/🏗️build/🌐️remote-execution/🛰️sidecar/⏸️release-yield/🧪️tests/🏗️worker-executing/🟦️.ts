/** 🏗️ Contract: the readiness loop yields to a worker that executes an action: the agent writes how many actions its worker runs, the loop reads it with the freshness and liveness rules of the policy, and the verdicts equal an independent Python judgment; the file is removed when nothing runs.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,existsSync,mkdirSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {spawnSync} from "node:child_process";
import {RELEASE_YIELD_POLICY_V1 as P,workerExecutingPathV1,workerExecutingV1,writeWorkerExecutingV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("a fresh row of a living agent with running actions says the worker executes, every other row says it does not, as an independent judgment does",()=>{
 const root=mkdtempSync(join(tmpdir(),"worker-executing-"));
 try{
  const input={...vectors,staleMilliseconds:P.workerExecuting.staleMilliseconds},run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8",input:JSON.stringify(input)});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as boolean[];
  for(const [index,row] of vectors.cases.entries()){
   const path=workerExecutingPathV1(root);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,row.row===null?"{damaged":JSON.stringify(row.row));
   expect(workerExecutingV1(root,vectors.nowMs,()=>row.alive),row.id).toBe(expected[index]!);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the agent writes the count of running actions and removes the row when none runs",()=>{
 const root=mkdtempSync(join(tmpdir(),"worker-executing-"));
 try{
  const path=workerExecutingPathV1(root);
  expect(workerExecutingV1(root)).toBe(false);
  writeWorkerExecutingV1(root,2);expect(existsSync(path)).toBe(true);expect(workerExecutingV1(root)).toBe(true);
  writeWorkerExecutingV1(root,0);expect(existsSync(path)).toBe(false);expect(workerExecutingV1(root)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
