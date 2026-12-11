import assert from "node:assert/strict";
import {mkdtempSync,writeFileSync,rmSync,mkdirSync} from "node:fs";
import {join,resolve} from "node:path";
const {ensureHostWardenV1}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"));
const {hostWardenDirectoryV1}=await import(resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts"));

const generated=resolve(import.meta.dirname,"🗑️generated");
mkdirSync(generated,{recursive:true});
const directory=mkdtempSync(join(generated,"warden-ensure-"));
const child=Bun.spawn([process.execPath,"-e","setInterval(()=>{},1000)"],{stdin:"ignore",stdout:"ignore",stderr:"ignore"});
try {
 const now=Date.now();let attempts=0;
 const stateDirectory=hostWardenDirectoryV1(directory);mkdirSync(stateDirectory,{recursive:true});
 writeFileSync(join(stateDirectory,"state.json"),JSON.stringify({pid:child.pid,atMs:now,code:"scratch"}));
 const options={directory,code:"scratch",spawn:()=>{attempts++;}};
 assert.deepEqual(ensureHostWardenV1({...options,nowMs:now}),{started:false,reason:"running"});
 child.kill();await child.exited;
 const after=ensureHostWardenV1({...options,nowMs:now+1});
 console.log(JSON.stringify({after,attempts}));
 assert.equal(attempts,1,"dead owner must be rechecked before a cached running answer");
} finally {child.kill();await child.exited;rmSync(directory,{recursive:true,force:true});}
