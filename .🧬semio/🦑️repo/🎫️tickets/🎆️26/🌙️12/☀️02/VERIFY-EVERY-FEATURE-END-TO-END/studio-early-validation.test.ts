import {test,expect,mock} from "bun:test";
import {fileURLToPath} from "node:url";
const base=new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",import.meta.url);
let starts=0;
const processModule=fileURLToPath(new URL("🏃️process/🟦️.ts",base));
const original=await import(processModule);
mock.module(processModule,()=>({...original,runCmd:()=>{starts++;throw Error("BUILD_STARTED");}}));
const {OsScript}=await import(fileURLToPath(new URL("🎛️commands/🧩️os/🟦️.ts",base)));
test("invalid Studio arguments fail before the normal or watch build",async()=>{
 for(const args of [["scene.studio","--"],["scene.studio","--help"],["scene.studio","--watch","--unknown"],["scene.studio","--param","bad"],["scene.studio","--policy","bad"],["--node"],[]]){
  starts=0;
  let error:unknown;
  try{await Reflect.apply(OsScript.prototype.run,{root:process.cwd()},[["run",...args]]);}catch(e){error=e;}
  expect(error).toBeInstanceOf(Error);
  expect(String(error)).not.toContain("BUILD_STARTED");
  expect(starts).toBe(0);
 }
},30000);
