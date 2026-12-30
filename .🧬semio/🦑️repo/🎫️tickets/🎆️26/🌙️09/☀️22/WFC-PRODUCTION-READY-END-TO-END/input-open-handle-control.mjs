import { open, mkdir, writeFile, rm } from "node:fs/promises";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";
const folder=resolve(process.argv[3] ?? join(import.meta.dirname,"🗑️generated","input-handle-control"));
if(process.argv[2]==="delete"){await rm(folder,{recursive:true});process.exit(0)}
await mkdir(folder,{recursive:true});const path=join(folder,"held");await writeFile(path,Buffer.from("verified immutable content"));const handle=await open(path,"r");
try{const before=await handle.stat({bigint:true});const hash=x=>createHash("sha256").update(x).digest("hex");const content=await handle.readFile();const child=spawn("repo",["tools","exec","--light","node","--",process.argv[1],"delete",folder],{stdio:"inherit"});const status=await new Promise((ok,fail)=>{child.once("error",fail);child.once("exit",code=>ok(code))});assert.equal(status,0);const after=await handle.stat({bigint:true});const bytes=Buffer.alloc(content.length);const read=await handle.read(bytes,0,bytes.length,0);assert.equal(read.bytesRead,content.length);assert.equal(hash(bytes),hash(content));console.log(JSON.stringify({sameInode:before.ino===after.ino,nlinkBefore:String(before.nlink),nlinkAfter:String(after.nlink),sizeBefore:String(before.size),sizeAfter:String(after.size),mtimeChanged:before.mtimeNs!==after.mtimeNs,ctimeChanged:before.ctimeNs!==after.ctimeNs,digest:hash(bytes)}));}finally{await handle.close();await rm(folder,{recursive:true,force:true})}
