import assert from "node:assert/strict";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
const {preparePersistentPhysicalLockV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts"));
const fixture=JSON.parse(readFileSync(new URL("./warden-launch-fence-fixture.json",import.meta.url),"utf8"));
const generated=resolve(import.meta.dirname,"🗑️generated");mkdirSync(generated,{recursive:true});
const hash=bytes=>createHash("sha256").update(bytes).digest("hex"),current=Buffer.from("test-owned immutable candidate bytes"),other=Buffer.from("different generation bytes"),expected=hash(current),old=hash(other),generation="a".repeat(64),otherGeneration="b".repeat(64);
const next=(child)=>new Promise((resolve,reject)=>{const timeout=setTimeout(()=>reject(Error("child IPC timeout")),10000);child.once("message",message=>{clearTimeout(timeout);resolve(message);});child.once("error",reject);});
for(const row of fixture.cases){
 const root=mkdtempSync(join(generated,"warden-launch-"));let child,gate;
 try{
  for(const [g,bytes] of [[generation,current],[otherGeneration,other]]){const dir=join(root,"g",g);mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"repo"),bytes);writeFileSync(join(dir,"pair.json"),JSON.stringify({frontend:hash(bytes)}));}
  if(row.content==="changed")writeFileSync(join(root,"g",generation,"repo"),"tampered candidate bytes");
  writeFileSync(join(root,"current.json"),JSON.stringify({generation:row.content==="other"?otherGeneration:generation}));
  gate=preparePersistentPhysicalLockV1(join(root,"fence.gate"));assert.equal(gate.tryLock(),true);gate.verify();
  child=spawn(process.execPath,[resolve(import.meta.dirname,"warden-launch-fence-child.mjs")],{stdio:["ignore","ignore","inherit","ipc"]});
  assert.deepEqual(await next(child),{kind:"ready"});
  const command={kind:"admit",root,generation,expected,request:row.request==="current"?expected:old};
  let pending=next(child);child.send(command);assert.deepEqual(await pending,{kind:"result",result:"busy"});
  gate.close();gate=undefined;pending=next(child);child.send(command);assert.deepEqual(await pending,{kind:"result",result:row.expect});
  child.disconnect();child.kill();await new Promise(resolve=>child.once("exit",resolve));child=undefined;
 }finally{gate?.close();if(child){child.kill();await new Promise(resolve=>child.once("exit",resolve));}rmSync(root,{recursive:true,force:true});}
}
console.log(`scratch gate and generation identity: ${fixture.cases.length} cases passed`);
