import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {fileURLToPath} from "node:url";
const file=fileURLToPath(new URL("./warden-ipc-candidate.mjs",import.meta.url));
async function trial(behavior,commit=true){
 const nonce="0123456789abcdef0123456789abcdef",digest="0123456789abcdef",child=spawn(process.execPath,[file,nonce,digest,behavior,"350"],{stdio:["ignore","ignore","pipe","ipc"]});
 let matched=false,taken=false,alive=true,err="";child.stderr.on("data",x=>err+=x);
 const exit=new Promise(resolve=>{child.once("exit",()=>{alive=false;resolve();});child.once("error",()=>{alive=false;resolve();});});
 child.on("message",m=>{if(m?.version!==1||m.nonce!==nonce||m.digest!==digest||m.pid!==child.pid)return;if(m.kind==="ready"&&alive){matched=true;if(commit)child.send({version:1,kind:"commit",nonce,digest});}else if(m.kind==="taken")taken=true;});
 await exit;assert.equal(err,"");return {matched,taken};
}
assert.deepEqual(await trial("normal"),{matched:true,taken:true});
assert.deepEqual(await trial("normal",false),{matched:true,taken:false});
for(const scenario of ["failure","forged","drift","timeout"])assert.deepEqual(await trial(scenario),{matched:false,taken:false});
console.log("real isolated Bun IPC: six handover scenarios passed");
