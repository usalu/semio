import {mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import Ajv from "ajv";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/";
const fixture=JSON.parse(readFileSync(base+"🧪️tests/🔣️.json","utf8")),rows=JSON.parse(readFileSync(base+"🧪️tests/retained-bootstrap.json","utf8"));
const {dependencyHealContractV1:contract,healDependencyTreeV1}=await import(pathToFileURL(resolve(base+"🟨️.mjs")).href);
const valid=new Ajv({$data:true,strict:false}).compile({type:"object",required:["held","live"],properties:{held:{const:{$data:"1/live"}}}});
const root=fileURLToPath(new URL("./🗑️generated/retained-bootstrap-oracle/",import.meta.url));
rmSync(root,{recursive:true,force:true});const live=join(root,"live"),held=join(root,"held");mkdirSync(live,{recursive:true});mkdirSync(held,{recursive:true});
writeFileSync(join(live,contract.lockFile),fixture.lock);
const plan=contract.keyPackages.map(name=>name+"@"+fixture.locked[name]),digest=createHash("sha256").update(plan.join("\n")).digest("hex").slice(0,contract.bootstrap.digestLength),directory=join(live,...contract.bootstrap.directory,digest);
mkdirSync(directory,{recursive:true});writeFileSync(join(directory,contract.manifestFile),"{}");
for(const name of contract.keyPackages){const p=join(directory,contract.linkDirectory,name);mkdirSync(p,{recursive:true});writeFileSync(join(p,"package.json"),JSON.stringify({name,version:fixture.locked[name],main:"index.js"}));writeFileSync(join(p,"index.js"),"module.exports={};");}
for(const row of rows){
 const lock=join(held,contract.lockFile),liveLock=join(live,contract.lockFile);rmSync(lock,{force:true});
 writeFileSync(liveLock,row.heldLock==="different-bytes"?Buffer.concat([Buffer.from(fixture.lock),Buffer.from([0x80])]):fixture.lock);
 if(row.heldLock!=="missing")writeFileSync(lock,row.heldLock==="different-bytes"?Buffer.concat([Buffer.from(fixture.lock),Buffer.from([0x81])]):row.heldLock==="same"?fixture.lock:row.heldLock==="different-other"?fixture.lock+"\n":fixture.lock.replaceAll(fixture.locked.typescript,"1.0.0"));
 const candidate=row.heldLock==="missing"?{}:{held:readFileSync(lock).toString("base64")},expected=!!valid({...candidate,live:readFileSync(liveLock).toString("base64")});
 assert.equal(expected,row.ready,row.name+" oracle");
 const result=await healDependencyTreeV1(held,{environment:{LANG:"en"},bootstrapRoot:live,run:async()=>{throw Error("unexpected install");}});
 assert.equal(result.status,expected?"ready":"cold",row.name);
 if(expected)assert.equal(result.directory,directory,row.name+" directory");
}
writeFileSync(join(live,contract.lockFile),fixture.lock);writeFileSync(join(held,contract.lockFile),fixture.lock);const cancelled=new AbortController();cancelled.abort();await assert.rejects(healDependencyTreeV1(held,{environment:{LANG:"en"},bootstrapRoot:live,signal:cancelled.signal}),{name:"AbortError"});
console.log("retained bootstrap agrees with Ajv on "+rows.length+" cases");
