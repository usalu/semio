import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,existsSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});
const script=resolve(import.meta.dirname,"warden-stale-race-child.mjs");
const wait=async(path)=>{const end=Date.now()+15000;while(!existsSync(path)){if(Date.now()>end)throw Error("scratch timeout "+path);await Bun.sleep(10);}};
async function trial(inflight){
 const directory=mkdtempSync(join(generated,"warden-mixed-")),children=[];
 try{
  const dead=Bun.spawn([process.execPath,"-e",""],{stdin:"ignore",stdout:"ignore",stderr:"ignore"});await dead.exited;writeFileSync(join(directory,"lock.json"),JSON.stringify({pid:dead.pid,start:"dead"}));
  const run=(id,mode)=>{const c=Bun.spawn([process.execPath,script,directory,id,mode],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});children.push(c);return c;};
  const newer=run("a","gate");await wait(join(directory,"read-a"));
  let older;
  if(inflight){older=run("b","race");await wait(join(directory,"read-b"));}
  writeFileSync(join(directory,"allow-a"),"");await wait(join(directory,"tick-a"));
  assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,newer.pid);
  if(inflight){
   writeFileSync(join(directory,"allow-b"),"");await wait(join(directory,"tick-b"));
   assert.equal(JSON.parse(readFileSync(join(directory,"lock.json"),"utf8")).pid,older.pid);
   assert.equal(newer.exitCode,null);assert.equal(older.exitCode,null);
  }else{
   older=run("b","race");await wait(join(directory,"result-b"));
   assert.equal(readFileSync(join(directory,"result-b"),"utf8"),"locked");assert.equal(existsSync(join(directory,"tick-b")),false);
  }
  writeFileSync(join(directory,"stop"),"");for(const c of children)assert.equal(await c.exited,0);
  console.log(inflight?"mixed scratch: older stale decision displaced gated owner":"mixed scratch: fresh old contender respected a live gated owner");
 }finally{for(const c of children)if(c.exitCode===null)c.kill();for(const c of children)await c.exited;rmSync(directory,{recursive:true,force:true});}
}
await trial(false);await trial(true);
