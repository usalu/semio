/** 🏠️ Contract: a script's `repoRoot` is the workspace of its issued caller, never the place its code was loaded from; the implementation's own checkout is `implementationRoot`, the stores' checkout is `originalRoot` (rows in `./🔣️.json`, independent `path.relative` oracle over the verification law). */
import {expect,test} from "bun:test";
import {relative,resolve} from "node:path";
import {BundleScript,ScriptRouter,readScriptPolicy,type ScriptInvocation} from "../../🟦️.ts";
import fixture from "./🔣️.json";

function invocation(capabilities:object):ScriptInvocation{
 const controller=new AbortController(),started=performance.now();
 return {policy:readScriptPolicy({version:1,owner:"pinned-lane",maximumElapsedMilliseconds:15000}),control:{signal:controller.signal,remainingMilliseconds:()=>Math.max(0,15000-(performance.now()-started)),publish:()=>{},yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))},capabilities};
}

test("a script born in a pinned implementation lane acts on its caller's workspace and reads the implementation from the lane",async()=>{
 const saved=process.env.SEMIO_WORKSPACE_ROOT;
 try{
  for(const row of fixture.rows){
   if(row.environment===null)delete process.env.SEMIO_WORKSPACE_ROOT;else process.env.SEMIO_WORKSPACE_ROOT=row.environment;
   const seen:Record<string,string>={};
   class Probe extends BundleScript{run():void{Object.assign(seen,{workspace:this.repoRoot,implementation:this.implementationRoot,original:this.originalRoot});}}
   await new ScriptRouter("/lanes/repo/owner",fixture.implementation).register("probe",Probe).run(["probe"],invocation(row.capabilities));
   expect(seen,row.id).toEqual({workspace:row.workspace,implementation:fixture.implementation,original:row.original});
   const held=row.capabilities as {workspaceRoot?:string;repositoryRoot?:string;originalRoot?:string},root=held.workspaceRoot??held.repositoryRoot,absolute=root!==undefined&&root.startsWith("/");
   const verified=absolute&&row.environment!==null&&[root,held.originalRoot??root].some(candidate=>relative(candidate,resolve(row.environment!))==="");
   expect(seen.workspace===root&&absolute&&(verified||root===fixture.implementation),row.id+" oracle").toBe(seen.workspace===root);
  }
 }finally{if(saved===undefined)delete process.env.SEMIO_WORKSPACE_ROOT;else process.env.SEMIO_WORKSPACE_ROOT=saved;}
});
