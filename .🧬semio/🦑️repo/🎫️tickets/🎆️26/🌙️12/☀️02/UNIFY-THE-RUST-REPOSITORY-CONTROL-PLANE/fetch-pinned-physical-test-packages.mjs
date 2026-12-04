/** 📦️ Fetches exact test dependencies and checks every archive against bun.lock before writing it. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join} from "node:path";

const [lockPath,directory,...names]=process.argv.slice(2);
const lock=await readFile(lockPath,"utf8");
await mkdir(directory,{recursive:true});
await Promise.all(names.map(async name=>{
 assert(/^(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+$/u.test(name));
 const mark="    "+JSON.stringify(name)+": [\n";
 const suffix=lock.slice(lock.indexOf(mark)+mark.length);
 assert(lock.includes(mark));
 const row=suffix.slice(0,suffix.indexOf("\n    ],"));
 const coordinate=JSON.parse(row.trimStart().split(",")[0]);
 assert(coordinate.startsWith(name+"@"));
 const version=coordinate.slice(name.length+1);
 assert(/^\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?$/u.test(version));
 const pin=row.match(/"sha512-([A-Za-z0-9+/=]+)"/u)?.[1];
 assert(pin);
 const leaf=name.split("/").at(-1);
 const url=new URL("https://registry.npmjs.org/"+name+"/-/"+leaf+"-"+version+".tgz");
 const response=await fetch(url,{signal:AbortSignal.timeout(20000),redirect:"error"});
 assert(response.ok,String(response.status)+" "+name);
 assert(Number(response.headers.get("content-length"))<=16777216);
 const bytes=Buffer.from(await response.arrayBuffer());
 assert(bytes.length<=16777216);
 assert.equal(createHash("sha512").update(bytes).digest("base64"),pin);
 const filename=name.replace("/","_")+"@"+version+".tgz";
 await writeFile(join(directory,filename),bytes);
 console.log(JSON.stringify({name,version,bytes:bytes.length,path:filename}));
}));
