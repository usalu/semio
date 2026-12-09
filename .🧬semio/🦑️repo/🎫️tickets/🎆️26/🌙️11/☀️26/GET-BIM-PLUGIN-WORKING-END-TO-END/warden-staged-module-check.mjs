import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
const patch=readFileSync(new URL("./warden-handover-module.patch",import.meta.url),"utf8");
const source=patch.split("\n").filter(line=>line.startsWith("+")&&!line.startsWith("+++ ")).map(line=>line.slice(1)).join("\n");
const javascript=new Bun.Transpiler({loader:"ts"}).transformSync(source);
const {createWardenCandidateV1,matchesWardenFenceV1}=await import("data:text/javascript;base64,"+Buffer.from(javascript).toString("base64"));
const file=fileURLToPath(new URL("./warden-ipc-candidate.mjs",import.meta.url));
const nonce="0123456789abcdef0123456789abcdef",digest="0123456789abcdef";
async function trial(behavior,change=false){
 const child=spawn(process.execPath,[file,nonce,digest,behavior,"450"],{stdio:["ignore","ignore","ignore","ipc"]});
 const exited=new Promise(resolve=>child.once("exit",resolve));let current=digest;const candidate=createWardenCandidateV1({child,nonce,digest,start:String(child.pid),identity:pid=>String(pid),validate:value=>value&&typeof value==="object"&&Object.keys(value).sort().join(",")==="digest,kind,nonce,pid,version",current:()=>current,now:Date.now,deadline:Date.now()+250});
 for(let i=0;i<60&&candidate.poll()==="pending";i++)await Bun.sleep(5);
 if(change)current="changed";const before=candidate.poll();let after=before;if(before==="ready"){assert.equal(candidate.commit(),true);for(let i=0;i<60&&candidate.poll()==="committing";i++)await Bun.sleep(5);after=candidate.poll();}
 await exited;return {before,after};
}
assert.deepEqual(await trial("normal"),{before:"ready",after:"committed"});
for(const name of ["failure","forged","drift","timeout"])assert.equal((await trial(name)).before,"failed");
assert.equal((await trial("normal",true)).before,"failed");
console.log("staged candidate module: real Bun IPC success, failure, forgery, drift and timeout passed");

const fence=JSON.parse(readFileSync(new URL("./warden-fence-fixture.json",import.meta.url),"utf8"));
const validateFence=value=>value&&typeof value==="object"&&Object.keys(value).sort().join(",")==="childPid,childStart,digest,expiresMs,nonce,parentPid,parentStart,version";
for(const row of fence.cases)assert.equal(matchesWardenFenceV1(row.record,fence.expected,fence.now,validateFence),row.accepted,row.name);
console.log("staged exact fence matches seven independent fixture cases");
