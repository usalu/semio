/** 📦 Composes the partial-face owner into virtual IFC geometry I/O sources. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {capWorldUpdates} from "./ifc-authored-cap-generic-overlay.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readR364ReleaseSource} from "./ifc-r364-release-source.ts";
const r364=await readR364ReleaseSource();
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
const prototype=dirname(appPath),subset=dirname(prototype),geometry=resolve(subset,"🚪️io/geometry");
const source=resolve(prototype,"ifc-cap-panel-source.ts"),oldCap=resolve(prototype,"ifc-axis-aligned-advanced-cap.ts"),oldBoundary=resolve(prototype,"ifc-straight-advanced-boundary.ts");
const cap=resolve(geometry,"authored-cap.ts"),boundary=resolve(geometry,"straight-advanced-boundary.ts"),world=resolve(geometry,"authored-cap-world.ts");
const ticket=resolve(import.meta.dirname,"ifc-authored-cap-world.ts");
const read=(path:string)=>readFileSync(path,"utf8");
const once=(text:string,before:string,after:string)=>{assert.equal(text.split(before).length,2,before);return text.replace(before,()=>after)};
const spec=(from:string,to:string)=>{let p=relative(dirname(from),to).split(sep).join("/");return p.startsWith(".")?p:"./"+p};
function rebase(text:string,from:string,to:string,rewrites:ReadonlyMap<string,string>){
 return text.replace(/(from\s+["'])([^"']+)(["'])/gu,(all,prefix:string,path:string,end:string)=>{
  if(!path.startsWith("."))return all;
  const target=resolve(dirname(from),path),next=rewrites.get(target)??target;
  return prefix+spec(to,next)+end;
 });
}
export function portableCapUpdates(){
 const updates=capWorldUpdates(),originalApp=updates.get(appPath)!;
 const ticketSpec=spec(appPath,ticket);
 let app=once(originalApp,'import {readIfcAuthoredCapWorld} from '+JSON.stringify(ticketSpec)+';','import {readIfcAuthoredCapWorld} from '+JSON.stringify(spec(appPath,world))+';');
 app=once(app,'progress:()=>{current();localizeCapPanel();}','progress:()=>current()');
 updates.set(appPath,app);
 for(const target of [cap,boundary,world])assert.equal(existsSync(target),false,target);
 const body=(text:string)=>text.split("\n").filter(line=>!line.startsWith("import ")).join("\n");
 for(const [old,name] of [[oldCap,"ifc-axis-aligned-advanced-cap.ts"],[oldBoundary,"ifc-straight-advanced-boundary.ts"]] as const)
  assert.equal(body(read(old)),body(read(resolve(import.meta.dirname,name))),name);
 const rewrites=new Map([[oldCap,cap],[oldBoundary,boundary],[resolve(import.meta.dirname,"ifc-axis-aligned-advanced-cap.ts"),cap]]);
 updates.set(boundary,rebase(read(oldBoundary),oldBoundary,boundary,rewrites));
 updates.set(cap,rebase(read(oldCap),oldCap,cap,rewrites));
 assert.equal(hash(read(ticket)),"60e0aa3bc5eeaca0cf04a9402a70f7fab30c16a7dd5648058c19bd90d4160928");
 updates.set(world,rebase(read(ticket),ticket,world,rewrites));
 const panel=read(source);updates.set(source,once(panel,'from "./ifc-axis-aligned-advanced-cap.ts"','from '+JSON.stringify(spec(source,cap))));
 return updates;
}
export function sourcePlan(){
 const updates=portableCapUpdates();
 const files:{file:string;before:string|null;after:string|null;bytes:number}[]=[];for(const [file,text] of updates){const original=r364.get(file)??(existsSync(file)?read(file):undefined);if(original===text)continue;files.push({file:relative(process.cwd(),file),before:original===undefined?null:hash(original),after:hash(text),bytes:Buffer.byteLength(text)});}for(const file of [oldCap,oldBoundary])files.push({file:relative(process.cwd(),file),before:hash(read(file)),after:null,bytes:0});return files;
}
if(import.meta.main){
 if(process.argv[2]==="--plan"){
  const plan=JSON.stringify({version:1,scope:"ifc-authored-face-world-preview",files:sourcePlan()},null,2)+"\n";
  writeFileSync(resolve(import.meta.dirname,"🗑️generated/ifc-authored-cap-portable-plan.json"),plan);
  console.log(JSON.stringify({plan:hash(plan),files:sourcePlan().length}));
 }else await standaloneReleaseCommand({app:appPath,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),scope:"ifc-authored-face-world-preview",updates:portableCapUpdates(),plan:[],planFile:"ifc-standalone-r999-plan.json"});
}
