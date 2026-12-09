import cases from "../../🧭️repo-cli/🧰️tools/🚀️exec/🧪️tests/runtime-independent-tools.json" with {type:"json"};
import {expect, test} from "bun:test";
import {existsSync, mkdtempSync, mkdirSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {requireTestToolV1} from "../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const delivered=join(dirname(import.meta.path),"native-repo-probe.exe");
const program=process.env.SEMIO_PUBLIC_TEST_REPO??(existsSync(delivered)?delivered:Bun.which("repo"));
const checkout=process.env.SEMIO_WORKSPACE_ROOT??process.cwd();

test("registered light tools run with no script runtime on a fresh machine state",()=>{
 if(!program)throw Error("Repo launcher not found");
 const python=requireTestToolV1("python");
 const root=mkdtempSync(join(tmpdir(),"repo-cold-"));
 try{
  const state=join(root,"s"),runtime=join(state,"runtime");
  mkdirSync(state);
  expect(state.length).toBeLessThanOrEqual(120);
  symlinkSync(join(checkout,"🧰️framework"),join(root,"🧰️framework"),process.platform==="win32"?"junction":"dir");
  writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:[]}));
  writeFileSync(join(root,"📋️project.json"),"{}");
  const environment=Object.fromEntries(Object.entries(process.env).filter(([key])=>!key.startsWith("SEMIO_")&&key!=="REPO_ROOT"));
  Object.assign(environment,{SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root,SEMIO_MACHINE_STATE_DIRECTORY:state,SEMIO_RUNTIME_CACHE:runtime,SEMIO_RUNTIME_MIRROR:"http://127.0.0.1:1",SEMIO_TOOL_PYTHON:python,SEMIO_REPO_PROFILE:"1"});
  const selected=cases.filter(row=>row.tool==="python");
  expect(selected.map(row=>row.language).sort()).toEqual(["de","en"]);
  for(const row of selected){
   const oracle=Bun.spawnSync([python,...row.arguments],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe",timeout:15000});
   expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
   const actual=Bun.spawnSync([program,"--repo",root,"--language="+row.language,"tools","exec","--light",row.tool,"--",...row.arguments],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe",timeout:15000});
   expect(actual.exitCode,actual.stderr.toString()).toBe(0);
   expect(actual.stdout.toString()).toBe(oracle.stdout.toString());
   expect(actual.stderr.toString()).not.toContain("door.runtime");
   expect(existsSync(runtime)).toBe(false);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
