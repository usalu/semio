/** 📦 Plans the ordinary R373 viewport implementation from the authenticated R372 cut. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {mixedRenderPath,mixedTexturePath} from "./ifc-mixed-editor-overlay.ts";
import {repeatCpuEditorUpdates} from "./ifc-repeat-cpu-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const modules={
 "ifc-cpu-face-pass.ts":"viewport-software-raster.ts",
 "ifc-cpu-texel-floor.ts":"viewport-texel-floor.ts",
 "ifc-gpu-texture-residency.ts":"viewport-texture-residency.ts",
 "ifc-mixed-gpu-face-plan.ts":"viewport-face-plan.ts",
 "ifc-mixed-gpu-frame.ts":"viewport-webgl-raster.ts",
 "ifc-mixed-gpu-preview.ts":"viewport-webgl-preview.ts",
 "ifc-mixed-repeat-atlas.ts":"viewport-repeat-atlas.ts",
 "ifc-repeat-cpu-preview.ts":"viewport-repeat-preview.ts",
 "ifc-texture-mixed-repeat-proof.ts":"viewport-repeat-bands.ts",
} as const;
const directory=dirname(appPath),digest=(text:string)=>createHash("sha256").update(text).digest("hex");
function relocate(text:string):string{
 return text.replace(/^(import .*? from )"([^"]+)";/gmu,(line,head,specifier:string)=>{
  const name=specifier.slice(specifier.lastIndexOf("/")+1) as keyof typeof modules;
  return modules[name]?head+'"./'+modules[name]+'";':line;
 });
}

/** 🖥️ Prepares a source plan whose normal app imports stay inside the prototype. */
export function portableRepeatViewport(base:ReadonlyMap<string,string>){
 const updates=repeatCpuEditorUpdates(base),changes=new Map<string,string>();
 for(const file of [appPath,mixedRenderPath,mixedTexturePath]){
  const body=updates.get(file);
  assert.ok(body&&body!==base.get(file));
  changes.set(file,relocate(body));
 }
 for(const [from,to] of Object.entries(modules)){
  const file=resolve(directory,to);
  assert.ok(file.length<=256&&Buffer.byteLength(file)<=256);
  assert.equal(readR372Ordinary(file),undefined,file);
  let body=readFileSync(resolve(import.meta.dirname,from),"utf8");
  if(from==="ifc-texture-mixed-repeat-proof.ts"){
   const split=body.indexOf("/** 🎨");
   assert.ok(split>0);body=body.slice(0,split).trimEnd()+"\n";
   body=body.replace("Experimental bounded Canvas compositor for one repeating texture axis.","Bounds clamped texture bands for one repeating texture axis.");
  }
  changes.set(file,relocate(body));
 }
 const plan=[...changes].map(([file,text])=>{
  const before=base.get(file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:digest(before),after:digest(text),bytes:Buffer.byteLength(text)};
 });
 return {updates:changes,plan};
}

if(import.meta.main){
 const {installed}=captureInstalledR372(),{updates,plan}=portableRepeatViewport(installed);
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-repeat-viewport",
  updates,plan,planFile:"ifc-standalone-r373-plan.json",
 });
}
