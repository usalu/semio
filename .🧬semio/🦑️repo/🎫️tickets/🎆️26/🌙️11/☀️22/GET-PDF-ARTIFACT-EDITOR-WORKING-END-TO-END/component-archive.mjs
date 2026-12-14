import {createHash} from "node:crypto";
import {lstat,open} from "node:fs/promises";
import {Writable} from "node:stream";
import {pipeline} from "node:stream/promises";
import {dirname,join} from "node:path";
import {createGunzip} from "node:zlib";

const same=(a,b)=>a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
/** 🗜️ Verifies one physical gzip against the compiler receipt, optionally retaining its bounded raw bytes. */
export async function verifiedComponentArchive(path,row,retain=false){
 const size=Number(row?.stamp?.size),digest=row?.sha256;
 if(typeof row?.stamp?.size!=="string"||!/^[1-9][0-9]*$/u.test(row.stamp.size)||!Number.isSafeInteger(size)||size<=0||size>512*1024*1024||!/^[a-f0-9]{64}$/u.test(digest??""))throw Error("Invalid component receipt");
 const directory=await lstat(dirname(path),{bigint:true}),before=await lstat(path,{bigint:true});
 if(!directory.isDirectory()||directory.isSymbolicLink()||before.dev!==directory.dev||!before.isFile()||before.isSymbolicLink()||before.nlink!==1n)throw Error("Physical single-link component archive required");
 const file=await open(path,"r");
 try{
  const opened=await file.stat({bigint:true});if(!same(before,opened))throw Error("Component archive changed before reading");
  const output=retain?Buffer.allocUnsafe(size):undefined,hash=createHash("sha256");let count=0;
  const sink=new Writable({write(chunk,_encoding,done){count+=chunk.length;if(count>size){done(Error("Component exceeds its receipt"));return;}hash.update(chunk);if(output)chunk.copy(output,count-chunk.length);done();}});
  await pipeline(file.createReadStream({autoClose:false}),createGunzip(),sink);
  const after=await file.stat({bigint:true}),named=await lstat(path,{bigint:true}),parent=await lstat(dirname(path),{bigint:true});
  if(parent.dev!==directory.dev||parent.ino!==directory.ino||!parent.isDirectory()||parent.isSymbolicLink()||!same(before,after)||!same(before,named)||!named.isFile()||named.isSymbolicLink()||named.nlink!==1n)throw Error("Component archive changed during reading");
  if(count!==size||hash.digest("hex")!==digest)throw Error("Component digest or size differs from receipt");
  return output;
 }finally{await file.close();}
}

/** 🧭️ Uses raw custody when present and only falls back to the adjacent archive when absent. */
export async function selectCustodyComponent(directory,name,row){
 const path=join(directory,name);
 try{await lstat(path);return {path,compressed:false,row};}
 catch(error){if(error?.code!=="ENOENT")throw error;}
 if(!row)throw Error("Missing component receipt " + name);
 return {path:path+".gz",compressed:true,row};
}
