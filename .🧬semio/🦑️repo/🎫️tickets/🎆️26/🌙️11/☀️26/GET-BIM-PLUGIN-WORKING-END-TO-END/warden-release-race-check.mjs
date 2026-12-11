import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,existsSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});
const script=resolve(import.meta.dirname,"warden-stale-race-child.mjs");
const wait=async(path)=>{const end=Date.now()+15000;while(!existsSync(path)){if(Date.now()>end)throw Error("scratch timeout "+path);await Bun.sleep(10);}};
async function trial(mode){
 const directory=mkdtempSync(join(generated,"warden-release-")),children=[];
 try{
  const dead=Bun.spawn([process.execPath,"-e",""],{stdin:"ignore",stdout:"ignore",stderr:"ignore"});await dead.exited;writeFileSync(join(directory,"lock.json"),JSON.stringify({pid:dead.pid,start:"dead"}));
  const run=id=>{const c=Bun.spawn([process.execPath,script,directory,id,mode],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});children.push(c);return c;};
  const a=run("a");await wait(join(directory,"read-a"));const b=run("b");
  if(mode==="release"){
   await wait(join(directory,"read-b"));writeFileSync(join(directory,"allow-a"),"");await wait(join(directory,"cleanup-a"));
   writeFileSync(join(directory,"allow-b"),"");await wait(join(directory,"tick-b"));assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,b.pid);
   writeFileSync(join(directory,"release-a"),"");await a.exited;assert.equal(existsSync(join(directory,"lock.json")),false);
   const c=run("c");await wait(join(directory,"tick-c"));assert.equal(b.exitCode,null);assert.equal(c.exitCode,null);
  }else{
   await wait(join(directory,"result-b"));assert.equal(readFileSync(join(directory,"result-b"),"utf8"),"locked");
   writeFileSync(join(directory,"allow-a"),"");await wait(join(directory,"cleanup-a"));
   const c=run("c");await wait(join(directory,"result-c"));assert.equal(readFileSync(join(directory,"result-c"),"utf8"),"locked");
   writeFileSync(join(directory,"release-a"),"");assert.equal(await a.exited,0);
   const d=run("d");await wait(join(directory,"tick-d"));assert.equal(d.exitCode,null);
  }
  writeFileSync(join(directory,"stop"),"");for(const c of children)assert.equal(await c.exited,0);
  console.log(mode==="release"?"unguarded scratch: old cleanup deleted successor lock and third child ticked":"serialized scratch: cleanup excluded contender; successor acquired after release");
 }finally{for(const c of children)if(c.exitCode===null)c.kill();for(const c of children)await c.exited;rmSync(directory,{recursive:true,force:true});}
}
await trial("release");await trial("gate-release");
