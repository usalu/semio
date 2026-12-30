import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {mkdir,readFile,writeFile,stat} from "node:fs/promises";
const {readCheckpointV1,writeCheckpointV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts"));
const generated=join(import.meta.dir,"🗑️generated");
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest();
const view=(bytes:Uint8Array)=>new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
const [mode,argument]=process.argv.slice(2);
if(mode==="fixture"){
 const fixture=JSON.parse(await readFile(join(import.meta.dir,"queue-custody-cases.json"),"utf8"));
 const origins=["g1-m03","g1-m12","g1-m14"],n=fixture.rows.length;
 const columns=[
  ["meta",Buffer.alloc(24)],["book.starts",Buffer.alloc(n*8)],["book.lengths",Buffer.alloc(n*2)],
  ["book.pages",Buffer.from(fixture.rows.map((row:any)=>row.path).join(""))],
  ["origins",Buffer.from(origins.join("\n"))],["queue.ids",Buffer.alloc(n*4)]
 ] as [string,Buffer][];
 for(const table of ["files","queue"]){
  for(const [name,width] of [["flags",1],["ms",8],["counter",4],["origin",2],["bytes",8],["sha",32]] as const)columns.push([table+"."+name,Buffer.alloc(n*width)]);
 }
 const parts=new Map(columns);
 parts.get("meta")!.writeDoubleLE(n,16);
 let pathOffset=0;
 const targets={files:[] as Buffer[],queue:[] as Buffer[]};
 for(const [index,row] of fixture.rows.entries()){
  const length=Buffer.byteLength(row.path);
  parts.get("book.starts")!.writeDoubleLE(pathOffset,index*8);
  parts.get("book.lengths")!.writeUInt16LE(length,index*2);
  parts.get("queue.ids")!.writeInt32LE(index,index*4);
  pathOffset+=length;
  for(const table of ["files","queue"] as const){
   const entry=row[table];
   if(entry===null)continue;
   const operation=entry.op==="put"?2:entry.op==="delete"?4:6;
   parts.get(table+".flags")![index]=1|operation|(entry.executable?8:0);
   parts.get(table+".ms")!.writeDoubleLE(entry.ms,index*8);
   parts.get(table+".origin")!.writeUInt16LE(origins.indexOf(entry.origin),index*2);
   if(entry.op==="put"){
    const body=Buffer.from(entry.content);
    parts.get(table+".bytes")!.writeDoubleLE(body.length,index*8);
    digest(body).copy(parts.get(table+".sha")!,index*32);
   }
   if(entry.op==="link"){
    const target=Buffer.from(entry.target),header=Buffer.alloc(8);
    header.writeUInt32LE(index); header.writeUInt32LE(target.length,4);
    targets[table].push(header,target);
   }
  }
 }
 for(const table of ["files","queue"] as const)parts.set(table+".targets",Buffer.concat(targets[table]));
 const dir=join(generated,"queue-test");await mkdir(dir);
 const file=join(dir,"state.ckp");
 await writeCheckpointV1(file,join(dir,"state.tmp"),{generation:1,paths:n,files:n-1,queue:n,parts:[...parts].map(([name,value])=>({name,bytes:[value]}))});
 await writeFile(join(dir,"state.wal"),"",{flag:"wx"});
 console.log(digest(await readFile(file)).toString("hex"));
}else if(mode==="cross-check"){
 const file=argument!;
 assert.equal((await stat(join(file,"..","state.wal"))).size,0);
 const parts=new Map<string,Uint8Array>();
 const names=new Set(["queue.flags","queue.bytes","queue.sha","queue.ids","queue.origin","origins"]);
 const header=await readCheckpointV1(file,(name,length)=>{
  if(!names.has(name))return;
  assert(length<8*1024*1024);
  const bytes=new Uint8Array(length);parts.set(name,bytes);return bytes;
 });
 assert(header);
 const n=header.queue,flags=parts.get("queue.flags")!,length=view(parts.get("queue.bytes")!),sha=Buffer.from(parts.get("queue.sha")!),ids=view(parts.get("queue.ids")!),origin=view(parts.get("queue.origin")!),origins=Buffer.from(parts.get("origins")!).toString("utf8").split("\n");
 assert.equal(flags.length,n);
 assert.equal(sha.length,n*32);
 assert.equal(ids.byteLength,n*4);
 assert.equal(origin.byteLength,n*2);
 const operations:Record<string,number>={},putOrigins:Record<string,number>={},puts=new Map<string,number>(),seen=new Set<number>();
 let putRowBytes=0;
 for(let i=0;i<n;i++){
  const id=ids.getInt32(i*4,true),flag=flags[i]!;
  assert(id>=0&&id<header.paths&&!seen.has(id));seen.add(id);
  const op=["invalid","put","delete","link"][(flag>>1)&3]!;
  assert(flag&1&&op!=="invalid");operations[op]=(operations[op]??0)+1;
  if(op!=="put")continue;
  const name=origins[origin.getUint16(i*2,true)];
  assert(name);
  putOrigins[name]=(putOrigins[name]??0)+1;
  const bytes=length.getFloat64(i*8,true),key=sha.subarray(i*32,i*32+32).toString("hex");
  assert(Number.isSafeInteger(bytes)&&bytes>=0&&(!puts.has(key)||puts.get(key)===bytes));
  puts.set(key,bytes);putRowBytes+=bytes;
 }
 console.log(JSON.stringify({generation:header.generation,rows:n,operations,putOrigins,uniquePuts:puts.size,putRowBytes,uniquePutBytes:[...puts.values()].reduce((a,b)=>a+b,0),payloadSha256:header.sha256}));
}else throw Error("select fixture or cross-check");
