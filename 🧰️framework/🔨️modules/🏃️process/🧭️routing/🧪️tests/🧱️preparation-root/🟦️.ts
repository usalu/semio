/** 🧱️ Contract: while a Cargo owner preparation runs a recipe, the recipe reads and writes the root its planner named (`SEMIO_WORKSPACE_ROOT` beside `SEMIO_CARGO_PREPARATION_ACTIVE`): the overlay of a captured cut, never the live checkout the cut was taken from, so generated output follows the held bytes and not the edits of peers; outside a preparation the original checkout is the root. Rows in `./🔣️.json`, independent `path.relative` oracle for the target.
 * @see ../../🟦️.ts `Script.preparationRoot` */
import {expect,test} from "bun:test";
import {isAbsolute,join,relative,resolve} from "node:path";
import {BundleScript,ScriptRouter,readScriptPolicy,type ScriptInvocation} from "../../🟦️.ts";
import fixture from "./🔣️.json";

function invocation(capabilities:object):ScriptInvocation{
 const controller=new AbortController(),started=performance.now();
 return {policy:readScriptPolicy({version:1,owner:"preparation-root",maximumElapsedMilliseconds:15000}),control:{signal:controller.signal,remainingMilliseconds:()=>Math.max(0,15000-(performance.now()-started)),publish:()=>{},yieldContinuation:()=>new Promise<void>(done=>setImmediate(done))},capabilities};
}

test("a recipe of a cut preparation acts on the cut, whatever the live checkout holds",async()=>{
 const saved={active:process.env.SEMIO_CARGO_PREPARATION_ACTIVE,root:process.env.SEMIO_WORKSPACE_ROOT};
 try{
  for(const row of fixture.rows){
   if(row.active===null)delete process.env.SEMIO_CARGO_PREPARATION_ACTIVE;else process.env.SEMIO_CARGO_PREPARATION_ACTIVE=row.active;
   process.env.SEMIO_WORKSPACE_ROOT=row.workspace;
   const seen:Record<string,string>={};
   class Probe extends BundleScript{run():void{Object.assign(seen,{preparation:this.preparationRoot,original:this.originalRoot,target:this.preparationCheckoutPath(row.path)});}}
   await new ScriptRouter("/cut/overlay/x",fixture.implementation).register("probe",Probe).run(["probe"],invocation(fixture.capabilities));
   expect(seen.preparation,row.id).toBe(row.preparation);expect(seen.original,row.id).toBe(row.original);expect(seen.target,row.id).toBe(row.target);
   expect(resolve(seen.preparation!,relative(fixture.implementation,row.path)),row.id+" oracle").toBe(row.target);
   expect(isAbsolute(seen.target!)&&join(seen.preparation!,relative(fixture.implementation,row.path))===seen.target).toBe(true);
  }
 }finally{for(const [key,value] of [["SEMIO_CARGO_PREPARATION_ACTIVE",saved.active],["SEMIO_WORKSPACE_ROOT",saved.root]] as const){if(value===undefined)delete process.env[key];else process.env[key]=value;}}
});
