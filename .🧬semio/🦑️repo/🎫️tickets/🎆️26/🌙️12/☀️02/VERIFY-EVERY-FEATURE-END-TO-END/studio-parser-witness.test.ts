import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {osRunArgumentsV1,osRunHasFlagV1,validateOsRunArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧩️os/🟦️.ts";
const executable=fileURLToPath(new URL("./🗑️generated/studio-parser-witness.exe",import.meta.url));
test("Studio command agrees with the extracted current Rust parser",()=>{
 const cases=[
  {args:["scene.studio"],ok:true,watch:false},
  {args:["scene.studio","--watch"],ok:true,watch:true},
  {args:["scene.studio","--node","--watch"],ok:true,watch:false},
  {args:["scene.studio","--node","--watch","--watch"],ok:true,watch:true},
  {args:["scene.studio","--node","--host-driver-policy"],ok:true,watch:false},
  {args:["scene.studio","--","--watch"],ok:false,watch:false},
  {args:["scene.studio","--watch","--"],ok:false,watch:false},
  {args:["scene.studio","--help","--watch"],ok:false,watch:false},
  {args:["scene.studio","--param","bad","--watch"],ok:false,watch:false},
  {args:["scene.studio","--policy","bad","--watch"],ok:false,watch:false},
  {args:["scene.studio","--param","x=y","--watch"],ok:true,watch:true},
  {args:["scene.studio","--policy","vigilant","--watch"],ok:true,watch:true}
 ];
 for(const row of cases){
  const result=spawnSync(executable,osRunArgumentsV1(row.args,"policy.json"),{encoding:"utf8",windowsHide:true});
  if(row.ok)expect(()=>validateOsRunArgumentsV1(row.args)).not.toThrow();
  else expect(()=>validateOsRunArgumentsV1(row.args)).toThrow();
  expect(result.status).toBe(row.ok?0:2);
  expect(osRunHasFlagV1(row.args,"--watch")).toBe(row.watch);
  if(row.ok)expect(result.stdout).toContain("watch="+row.watch);
 }
},30000);
