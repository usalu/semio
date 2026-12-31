/** 🧩 Composes the owned R365 source, authored-face preview and focused draft fence. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {r364PortableOwnedSource} from "./ifc-r364-portable-owned.ts";
import {portableCapUpdates,sourcePlan} from "./ifc-authored-cap-portable.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const oldAppHash="94983e9366708ae93701d7abe45614a67244b788ad47e6d232783ff608d80758";
const dropHash="210618036ac8ff783e6f5a4fdddfc4bb0b1bf8b21583021b5e5127c5a3048e20";
const donor=readFileSync(resolve(import.meta.dirname,"ifc-focused-draft-replacement-overlay.ts"),"utf8");
assert.equal(sha(donor),"473b25b9d944231889ab9f1c6c31c1812e90440239e7db1413953bd51dfd170d");
const extract=(name:string)=>{const match=donor.match(new RegExp("const "+name+"=`([\\s\\S]*?)`;"));assert.ok(match);return match[1]!};
const before=extract("before"),after=extract("after");
const r365=await r364PortableOwnedSource(),original=r365.get(appPath)!;
assert.equal(sha(original),oldAppHash);
assert.equal(original.split(before).length,2);
assert.equal(sha(original.replace(before,()=>after)),dropHash);
const cap=portableCapUpdates(),capPlan=sourcePlan();
export const updates=new Map(r365);
for(const entry of capPlan)if(entry.after!==null){
 const file=resolve(entry.file),value=cap.get(file);assert.ok(value!==undefined);assert.equal(sha(value),entry.after);
 if(file===appPath){assert.equal(entry.before,oldAppHash);assert.equal(value.split(before).length,2);updates.set(file,value.replace(before,()=>after));}
 else updates.set(file,value);
}
export const removals=new Map(capPlan.filter(entry=>entry.after===null).map(entry=>{assert.ok(entry.before);return [resolve(entry.file),entry.before] as const}));
for(const [file,text] of updates){assert.ok(!removals.has(file));for(const line of text.split("\n"))if(/^import /.test(line))assert.ok(!line.includes("🎫️tickets"),file);}
export const plan=[...[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text) as string|null,bytes:Buffer.byteLength(text)})),...[...removals].map(([file,digest])=>({file:relative(process.cwd(),file),before:digest,after:null,bytes:0}))];
export const scope="ifc-standalone-authored-cap-and-focused-drop";
if(import.meta.main){
 if(process.argv[2]==="--plan"){
  const receipt=JSON.stringify({version:1,scope,files:plan},null,2)+"\n";
  writeFileSync(resolve(import.meta.dirname,"🗑️generated/ifc-standalone-r366-plan.json"),receipt);
  console.log(JSON.stringify({plan:sha(receipt),files:plan.length,removals:removals.size}));
 }else await standaloneReleaseCommand({app:appPath,html:resolve(dirname(appPath),"index.html"),build:resolve(dirname(appPath),"build.ts"),scope,updates,plan:[],planFile:"ifc-standalone-r999-plan.json"});
}
