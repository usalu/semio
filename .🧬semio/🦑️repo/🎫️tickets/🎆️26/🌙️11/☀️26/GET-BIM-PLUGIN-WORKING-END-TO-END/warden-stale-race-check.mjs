import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,existsSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});
const childScript=resolve(import.meta.dirname,"warden-stale-race-child.mjs");
const wait=async(path)=>{const end=Date.now()+15000;while(!existsSync(path)){if(Date.now()>end)throw Error("scratch timeout "+path);await Bun.sleep(10);}};
async function trial(mode){
 const directory=mkdtempSync(join(generated,"warden-stale-race-"));let a,b,c;
 try{
  const dead=Bun.spawn([process.execPath,"-e",""],{stdin:"ignore",stdout:"ignore",stderr:"ignore"});await dead.exited;
  writeFileSync(join(directory,"lock.json"),JSON.stringify({pid:dead.pid,start:"dead"}));
  const run=id=>Bun.spawn([process.execPath,childScript,directory,id,mode],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});
  a=run("a");await wait(join(directory,"read-a"));b=run("b");
  if(mode.startsWith("gate")){
   await wait(join(directory,"result-b"));assert.equal(readFileSync(join(directory,"result-b"),"utf8"),"locked");
   if(mode==="gate-crash"){
    a.kill();await a.exited;c=run("c");await wait(join(directory,"read-c"));writeFileSync(join(directory,"allow-c"),"");await wait(join(directory,"tick-c"));
   }else{writeFileSync(join(directory,"allow-a"),"");await wait(join(directory,"tick-a"));}
   assert.equal(existsSync(join(directory,"tick-b")),false);
  }else{
   await wait(join(directory,"read-b"));writeFileSync(join(directory,"allow-a"),"");await wait(join(directory,"tick-a"));
   assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,a.pid);
   writeFileSync(join(directory,"allow-b"),"");await wait(join(directory,"tick-b"));
   assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,b.pid);
   assert.equal(a.exitCode,null);assert.equal(b.exitCode,null);
  }
  writeFileSync(join(directory,"stop"),"");if(mode!=="gate-crash")assert.equal(await a.exited,0);assert.equal(await b.exited,0);if(c)assert.equal(await c.exited,0);
  console.log(mode==="gate-crash"?"serialized scratch: crashed gate owner releases kernel lock":mode==="gate"?"serialized scratch: contender refused while owner ticks":"unguarded scratch: two live contenders tick after stale-lock replacement");
 }finally{if(a?.exitCode===null)a.kill();if(b?.exitCode===null)b.kill();if(c?.exitCode===null)c.kill();if(a)await a.exited;if(b)await b.exited;if(c)await c.exited;rmSync(directory,{recursive:true,force:true});}
}
await trial("race");await trial("gate");await trial("gate-crash");
