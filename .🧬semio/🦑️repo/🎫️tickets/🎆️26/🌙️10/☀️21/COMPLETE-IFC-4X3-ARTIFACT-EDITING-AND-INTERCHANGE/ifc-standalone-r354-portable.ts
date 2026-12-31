/** 📦 Composes cooperative large-column proof while preserving native small SI admission. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {largeColumnUpdates,unitPath} from "./ifc4-large-column-overlay.ts";
import {updates as draft} from "./ifc-standalone-r353-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

function once(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
export const updates=largeColumnUpdates(draft);
let unit=updates.get(unitPath)!;
unit=once(unit,"source.length<1||source.length>2097152)fail();","source.length<1)fail();");
unit=once(unit," for(let i=0;i<source.length;i+=4096){check();control.progress('column-unit-fence-input',i,source.length);await control.yieldControl()}if(new TextEncoder().encode(source).length>2097152)fail();check();",
  " const large=length>4096;\n if(large){\n  if(source.length>2097152)fail();\n  for(let i=0;i<source.length;i+=4096){check();control.progress('column-unit-fence-input',i,source.length);await control.yieldControl();}\n  if(new TextEncoder().encode(source).length>2097152)fail();\n }\n check();");
unit=once(unit,"{maxInputLength:2097152,maxWork:16000000,maxDepth:64,progress:",
  "{...(large?{maxInputLength:2097152,maxWork:16000000,maxDepth:64}:{}),progress:");
updates.set(unitPath,unit);

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-bounded-large-column",updates,plan,planFile:"ifc-standalone-r354-plan.json",
});
