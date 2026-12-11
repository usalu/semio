import assert from "node:assert/strict";
import {readFileSync,mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {createRequire} from "node:module";
import {hostPolicy} from "./warden-stage-loader-poll-recovery.mjs";

const file=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),base=dirname(file),require=createRequire(file);
let source=readFileSync(file,"utf8");
const old='if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string};if(alive(lock.pid)&&(lock.start===""||wardenProcessStartV1(lock.pid,platform)===lock.start))return lock.pid;}';
const replacement='if(isHostWardenV1("Lock",held)){const lock=held as {pid:number;start:string},status=processPidLivenessV1(lock.pid);if(status==="unknown")return lock.pid;if(status==="present"){const observed=wardenProcessStartV1(lock.pid,platform);if(lock.start===""||observed===""||observed===lock.start)return lock.pid;}}';
assert.equal(source.split(old).length,2);
if(process.argv.includes("--fixed")){
 source=source.replace(old,replacement).replace('import {processPidExistsV1,','import {processPidExistsV1,processPidLivenessV1,');
 const identity=resolve(base,"../../../../🔖️identity/🟦️.ts"),detail=resolve(dirname(identity),"🫀️pid-existence/🟦️.ts");
 source=source.replace('processPidExistsV1,processPidLivenessV1,','processPidExistsV1,');
 source='import {processPidLivenessV1} from '+JSON.stringify(pathToFileURL(detail).href)+';\n'+source;
}
if(process.argv.includes("--unknown-start"))source=source.replaceAll("wardenProcessStartV1(lock.pid,platform)",'""');
source=source.replaceAll("import.meta.url",JSON.stringify(pathToFileURL(file).href)).replace(/(from\s+["']|import\(["'])([^"']+)(["'])/gu,(all,prefix,name,quote)=>{const target=name.startsWith(".")?resolve(base,name):name.startsWith("@")?require.resolve(name):undefined;return target?prefix+pathToFileURL(target).href+quote:all;});
const module=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});const directory=mkdtempSync(join(generated,"warden-lock-"));
const child=Bun.spawn([process.execPath,"-e","setInterval(()=>{},1000)"],{stdin:"ignore",stdout:"ignore",stderr:"ignore"});const originalKill=process.kill;
try{
 const dead=process.argv.includes("--dead"),matching=process.argv.includes("--matching");
 const start=matching?module.wardenProcessStartV1(child.pid):"opaque-start";if(matching)assert.notEqual(start,"");
 writeFileSync(join(directory,"lock.json"),JSON.stringify({pid:child.pid,start}));
 if(dead){child.kill();await child.exited;}
 process.kill=(pid,signal)=>{if(!dead&&!matching&&!process.argv.includes("--unknown-start")&&pid===child.pid&&signal===0)throw Object.assign(new Error("scratch probe unavailable"),{code:"EIO"});return originalKill(pid,signal);};
 let samples=0;const ports={directory,now:Date.now,write:()=>{},mode:()=>"observe",sample:async()=>{samples++;return {totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000};},table:async()=>[],signal:()=>{throw Error("no signalling");},sleep:async()=>{}};
 const result=await module.runHostWardenLoopV1({ports,hostPolicy,lightDoors:[],tables:{roots:["^/never"],never:[],kinds:[]},maxTicks:1});
 console.log(JSON.stringify({reason:result.reason,samples}));assert.equal(result.reason,dead?"limit":"locked");assert.equal(samples,dead?1:0);
 if(!dead)assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,child.pid);
}finally{process.kill=originalKill;child.kill();await child.exited;rmSync(directory,{recursive:true,force:true});}
