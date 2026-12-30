import { readFile,writeFile,mkdir,lstat } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join,dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { strict as assert } from "node:assert";
const ticket=dirname(fileURLToPath(import.meta.url)),gen=join(ticket,"🗑️generated"),c7=join(gen,"c7"),c8=join(gen,"c8"),lock="🧰️framework/Cargo.lock";
const receipt=JSON.parse(await readFile(join(gen,"cancellation-c7-receipt.json"),"utf8"));
const meta=JSON.parse(await readFile(join(c8,"stage.json"),"utf8"));
const hash=b=>createHash("sha256").update(b).digest("hex");
const expectedLock="67deebf851b97a2067decb9a44b18182763075efc683b4e3badfb1c87b0591f9";
assert.equal(receipt.stage,"c7");assert.equal(meta.id,"c8");assert.deepEqual(meta.deletes,[]);
assert.equal(receipt.files["tree/"+lock],expectedLock);assert.equal(hash(await readFile(lock)),expectedLock);
assert.equal(Object.keys(meta.bases).length,4);
for(const [p,h] of Object.entries(meta.bases)){
 assert.equal(receipt.live[p],h,p);assert.equal(hash(await readFile(p)),h,p);
 assert.equal(hash(await readFile(join(c8,"base",h))),h,p);
}
for(const [p,h] of Object.entries(receipt.files))assert.equal(hash(await readFile(join(c7,p))),h,p);
const files={};
for(const [p,h] of Object.entries(receipt.files)){
 if(p==="tree/"+lock)continue;
 const relative=p.slice("tree/".length);
 if(!Object.hasOwn(meta.bases,relative))assert.equal(await lstat(relative).catch(e=>{if(e.code==="ENOENT")return null;throw e;}),null,"new fixture exists: "+relative);
 const dest=join(c8,p);assert(dest.length<=256,p);await mkdir(dirname(dest),{recursive:true});await writeFile(dest,await readFile(join(c7,p)));assert.equal(hash(await readFile(dest)),h,p);files[p]=h;
}
assert.equal(Object.keys(files).length,7);
assert.equal(hash(await readFile(lock)),expectedLock);
for(const [p,h] of Object.entries(meta.bases))assert.equal(hash(await readFile(p)),h,p);
await writeFile(join(gen,"cancellation-c8-receipt.json"),JSON.stringify({stage:"c8",live:meta.bases,liveLock:{path:lock,sha256:expectedLock},files},null,2)+"\n",{flag:"wx"});
console.log(JSON.stringify({stage:"c8",files:7,bases:4,liveLock:expectedLock}));
