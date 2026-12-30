import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {open,readFile} from "node:fs/promises";
import {join} from "node:path";

const observation=JSON.parse(await readFile(process.argv[2],"utf8"));
const groups=new Map();
for(const row of observation.matches){
 assert.match(row.origin,/^g1-[a-z0-9-]+$/);
 assert(Number.isSafeInteger(row.segment)&&row.segment>=0);
 assert(Number.isSafeInteger(row.offset)&&row.offset>=0);
 const file=join("/Volumes/semio-store/v1/origins",row.origin,"segments",String(row.segment).padStart(12,"0")+".jsonl");
 if(!groups.has(file))groups.set(file,[]);
 groups.get(file).push(row);
}
let checked=0;
for(const [file,rows] of groups){
 const handle=await open(file,"r");
 try{
  const before=await handle.stat();
  const buffer=Buffer.alloc(64*1024);
  for(const row of rows){
   const {bytesRead}=await handle.read(buffer,0,buffer.length,row.offset);
   const length=buffer.subarray(0,bytesRead).indexOf(10)+1;
   assert(length>0);
   const line=buffer.subarray(0,length);
   assert.equal(createHash("sha256").update(line).digest("hex"),row.lineSha256);
   const event=JSON.parse(line);
   assert.equal(event.path,row.path);
   assert.equal(event.operation,row.operation);
   assert.equal(event.sha256,row.eventSha256);
   assert(event.hlc.endsWith("-"+row.origin));
   checked++;
  }
  const after=await handle.stat();
  assert.equal(after.ino,before.ino);
  assert.equal(after.size,before.size);
  assert.equal(after.mtimeMs,before.mtimeMs);
 }finally{await handle.close();}
}
assert.equal(checked,observation.summary.overlapEvents);
console.log(JSON.stringify({checked,segments:groups.size}));
