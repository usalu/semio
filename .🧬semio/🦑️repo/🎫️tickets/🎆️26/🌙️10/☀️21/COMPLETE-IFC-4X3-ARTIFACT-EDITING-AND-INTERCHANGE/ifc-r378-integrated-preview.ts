/** 📦 Combines tiled textures and certified solids into ordinary IFC editor source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {captureR373SourceCut} from "./ifc-r373-installed.ts";
import {highDpiTextureUpdates} from "./ifc-high-dpi-viewport-overlay.ts";
import {certifiedTypeAppUpdates} from "./ifc-certified-type-app.ts";
import {solidWorldPath} from "./ifc-authored-solid-world-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),geometry=resolve(directory,"../🚪️io/geometry");
const certified=resolve(import.meta.dirname,"ifc-certified-type-solid.ts"),boundary=resolve(import.meta.dirname,"ifc-authored-closed-solid.ts");
const relocated=new Map([
 [solidWorldPath,resolve(geometry,"authored-solid-world.ts")],
 [certified,resolve(geometry,"certified-type-solid.ts")],
 [boundary,resolve(geometry,"authored-closed-solid.ts")],
]);
const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
function moveImports(body:string,first:string,last:string){
 return body.replace(/^(import .*? from )"([^"]+)";/gmu,(line,head,reference:string)=>{
  if(!reference.startsWith("."))return line;
  const from=resolve(dirname(first),reference),to=relocated.get(from)??from;
  if(first===last&&from===to)return line;
  const raw=relative(dirname(last),to).split(sep).join("/");
  return head+JSON.stringify(raw.startsWith(".")?raw:"./"+raw)+";";
 });
}

/** 🔗 Keeps the source changes independent until their common R372 cut is verified. */
export async function integratedIfcPreview(){
 const {installed,baseline}=await captureR373SourceCut();
 const solids=certifiedTypeAppUpdates(installed,baseline),common=highDpiTextureUpdates(installed,baseline);
 for(const [path,body] of solids){
  const first=baseline.get(path),current=common.get(path);
  if(current!==undefined&&current!==first&&current!==body){assert.equal(body,first,path);continue;}
  common.set(path,body);
 }
 for(const source of [certified,boundary])common.set(source,readFileSync(source,"utf8"));
 const updates=new Map<string,string>();
 for(const [path,body] of common){
  const target=relocated.get(path)??path;
  assert.ok(Buffer.byteLength(target)<=256&&!updates.has(target),target);
  updates.set(target,moveImports(body,path,target));
 }
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:digest(before),after:digest(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await integratedIfcPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-integrated-preview",
  updates,plan,planFile:"ifc-standalone-r379-plan.json",
 });
}
