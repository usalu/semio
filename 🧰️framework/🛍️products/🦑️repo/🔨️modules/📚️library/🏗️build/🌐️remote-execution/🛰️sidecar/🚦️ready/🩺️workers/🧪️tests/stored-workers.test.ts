import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {storeGateV1} from "../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {hasStoredWorkersAsyncV1,hasStoredWorkersV1} from "../🟦️.ts";
import fixture from "./stored-workers.json" with {type:"json"};

test("async worker presence follows the same physical origin rules as Python",async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"stored-workers-"));
 try{for(const row of fixture){
  const root=join(base,row.name),origins=join(root,"v1","origins");mkdirSync(origins,{recursive:true});for(const entry of row.entries){const path=join(origins,entry.name);if(entry.kind==="dir")mkdirSync(path);else writeFileSync(path,"");}
  expect(await storeGateV1.settle(root)).toBe("ok");
  const oracle=spawnSync(requireTestToolV1("python"),["-I","-c","import os,re,sys; print(int(any(e.is_dir(follow_symlinks=False) and re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9._-]{0,63}',e.name) and not e.name.endswith('-server') for e in os.scandir(sys.argv[1]))))",origins],{encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);expect(Number(oracle.stdout.trim())).toBe(Number(row.expected));
  expect(await hasStoredWorkersAsyncV1(root,new AbortController().signal),row.name).toBe(row.expected);expect(hasStoredWorkersV1(root),row.name).toBe(row.expected);
 }const controller=new AbortController(),reason=Error("cancelled");controller.abort(reason);await expect(hasStoredWorkersAsyncV1(base,controller.signal)).rejects.toBe(reason);
 }finally{rmSync(base,{recursive:true,force:true});}
});
