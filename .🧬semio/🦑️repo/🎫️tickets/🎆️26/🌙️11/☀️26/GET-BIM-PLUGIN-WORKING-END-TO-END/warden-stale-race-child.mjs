import assert from "node:assert/strict";
import {readFileSync,writeFileSync,existsSync} from "node:fs";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
import {createRequire} from "node:module";
import {hostPolicy} from "./warden-stage-loader-poll-recovery.mjs";

const [directory,id,mode]=process.argv.slice(2),file=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),base=dirname(file),require=createRequire(file);
let source=readFileSync(file,"utf8"),needle="\n   rmSync(lockFile,{force:true});";
assert.equal(source.split(needle).length,2);
source=source.replace(needle,'writeFileSync(join(directory,"read-"+process.env.SCRATCH_RACE_ID),"ready");const barrierDeadline=Date.now()+10000;while(!existsSync(join(directory,"allow-"+process.env.SCRATCH_RACE_ID))){if(Date.now()>barrierDeadline)throw Error("scratch barrier timeout");Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);}'+needle);
source=source.replace('import {', 'import {existsSync} from "node:fs";\nimport {');
if(mode.startsWith("gate")){
 const opening='const tryLock=():number|undefined=>{',closing='\n const lockDeadline=';
 assert.equal(source.split(opening).length,2);assert.equal(source.split(closing).length,2);
 source=source.replace(opening,opening+'const gate=preparePersistentPhysicalLockV1(join(directory,"recovery.gate"));if(!gate.tryLock()){gate.close();return 0;}try{gate.verify();');
 source=source.replace(closing,'\n finally{gate.close();}\n };'+closing);
 source=source.replace('  return 0;\n };\n finally','  return 0;\n }\n finally');
 const physical=resolve(base,"../../../../🔒️leases/📁️physical/🟦️.ts");
 source='import {preparePersistentPhysicalLockV1} from '+JSON.stringify(pathToFileURL(physical).href)+';\n'+source;
}
if(mode.includes("release")){
 const cleanup='try{const held=readJson(lockFile);if(isHostWardenV1("Lock",held)&&(held as {pid:number}).pid===process.pid)rmSync(lockFile,{force:true});}catch{}';
 assert.equal(source.split(cleanup).length,2);
 const pause='if(process.env.SCRATCH_RACE_ID==="a"){writeFileSync(join(directory,"cleanup-a"),"ready");const until=Date.now()+10000;while(!existsSync(join(directory,"release-a"))){if(Date.now()>until)throw Error("scratch release timeout");Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);}}';
 const remove='const held=readJson(lockFile);'+pause+'if(isHostWardenV1("Lock",held)&&(held as {pid:number;start:string}).pid===process.pid'+(mode.startsWith("gate")?'&&(held as {pid:number;start:string}).start===selfStart&&selfStart!==""':'')+')rmSync(lockFile,{force:true});';
 const guarded=mode.startsWith("gate")?'const gate=preparePersistentPhysicalLockV1(join(directory,"recovery.gate"));try{if(gate.tryLock()){gate.verify();'+remove+'}}finally{gate.close();}':remove;
 source=source.replace(cleanup,'try{'+guarded+'}catch{}');
}
source=source.replaceAll("import.meta.url",JSON.stringify(pathToFileURL(file).href)).replace(/(from\s+["']|import\(["'])([^"']+)(["'])/gu,(all,prefix,name,quote)=>{const target=name.startsWith(".")?resolve(base,name):name.startsWith("@")?require.resolve(name):undefined;return target?prefix+pathToFileURL(target).href+quote:all;});
process.env.SCRATCH_RACE_ID=id;
const module=await import("data:text/javascript;base64,"+Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(source)).toString("base64"));
const ports={directory,now:Date.now,write:()=>{},mode:()=>"observe",sample:async()=>{writeFileSync(join(directory,"tick-"+id),"tick");if(!(mode.includes("release")&&id==="a"))while(!existsSync(join(directory,"stop")))await Bun.sleep(5);return {totalMegabytes:16384,availableMegabytes:10000,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:4000,swapVolumeFreeMegabytes:50000};},table:async()=>[],signal:()=>{throw Error("scratch never signals");},sleep:async()=>{}};
const result=await module.runHostWardenLoopV1({ports,hostPolicy,lightDoors:[],tables:{roots:["^/never"],never:[],kinds:[]},maxTicks:1});
writeFileSync(join(directory,"result-"+id),result.reason);
