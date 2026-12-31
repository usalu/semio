import { speedRunArgumentsV1 } from "./bim-speed-run.ts";
import { upgradeProofArgumentsV1 } from "./site/upgrade-proof-run.mjs";
import { acceptanceBrowserEnvironmentV1 } from "./bim-acceptance-runner.mjs";
import { expect,test } from "bun:test";
import { mkdir,mkdtemp,realpath,rm } from "node:fs/promises";
import { join } from "node:path";
import { withBimBrowserRuntimeV1 } from "./bim-browser-runtime.ts";
test("browser runtime uses retained candidate custody and restores machine state",async()=>{
 const base=await realpath(await mkdtemp(join(import.meta.dirname,"🗑️generated","bu-"))),workspace=join(base,"w"),sourceRoot=join(base,"s"),state=join(workspace,".cache"),signal=new AbortController().signal;
 try{
  await mkdir(state,{recursive:true});await mkdir(sourceRoot);const digest="a".repeat(64),before=process.env.SEMIO_MACHINE_STATE_DIRECTORY,events:string[]=[];
  const build={workspace,state,candidateDigest:digest,storeReceipt:join(workspace,"output.json"),task:"bim"};
  const runtime={sourceRoot,root:workspace,verify:async()=>{}};
  const ports={read:async()=>build,capture:async(request:any,body:any)=>{events.push("capture");expect(request.workspace).toBe(workspace);expect(request.environment.SEMIO_MACHINE_STATE_DIRECTORY).toBe(state);return body({});},project:async(_:any,outputs:any,body:any)=>{events.push("project");expect(outputs).toEqual(["output.json"]);return body(runtime);}};
  const request={sourceRoot,sourceCut:digest,buildPath:"/build",buildPin:"b".repeat(64),signal};
  expect(await withBimBrowserRuntimeV1(request,async value=>{events.push("body");expect(value).toBe(runtime);return "done";},ports as any)).toBe("done");
  expect(events).toEqual(["capture","project","body"]);expect(process.env.SEMIO_MACHINE_STATE_DIRECTORY).toBe(before);
  await expect(withBimBrowserRuntimeV1({...request,sourceCut:"f".repeat(64)},async()=>{},ports as any)).rejects.toThrow("candidate runtime");
  await expect(withBimBrowserRuntimeV1(request,async()=>{throw Error("failure");},ports as any)).rejects.toThrow("failure");
  expect(process.env.SEMIO_MACHINE_STATE_DIRECTORY).toBe(before);
 }finally{await rm(base,{recursive:true,force:true});}
});

test("release browser producers require the pinned retained build",()=>{
 const path=join(import.meta.dirname,"candidate"),pin="a".repeat(64);
 const speed=["--candidate",path,"--browser-proof",path,"--browser-proof-pin",pin,"--out",path,"--source-origin",path,"--guarded-build",path,"--guarded-build-sha256",pin];
 expect(speedRunArgumentsV1(speed).build).toBe(path);
 for(const invalid of [speed.slice(0,-2),speed.slice(0,-4),[...speed.slice(0,-1),"bad"]])expect(()=>speedRunArgumentsV1(invalid)).toThrow();
 const upgrade=[path,path,path,path,path,path,pin,pin,path,pin,path,path,pin];
 expect(upgradeProofArgumentsV1(upgrade).buildPath).toBe(path);
 for(const invalid of [upgrade.slice(0,-2),[...upgrade.slice(0,-1),"bad"], [...upgrade,"extra"]])expect(()=>upgradeProofArgumentsV1(invalid)).toThrow();
 const environment=acceptanceBrowserEnvironmentV1({}, {home:"http://localhost",runtimeRoot:path,"--source-root":"/sealed","--provenance":"/proof","--publication":"release","--component-sha256":pin}, "/publication");
 expect(environment.BIM_SOURCE_ROOT).toBe(path);
});
