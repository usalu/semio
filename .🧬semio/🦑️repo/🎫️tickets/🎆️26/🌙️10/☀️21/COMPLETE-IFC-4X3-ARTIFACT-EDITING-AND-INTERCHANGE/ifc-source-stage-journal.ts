/** 📦 Captures and converges an authenticated standalone source cut after interruption. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {link,lstat,mkdtemp,open,readFile,realpath,rename,rm,unlink} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";

type Entry=Readonly<{file:string;before:string|null;after:string;bytes:number}>;
type Plan=Readonly<{version:number;scope:string;files:readonly Entry[]}>;
type Authority=Readonly<{root:string;journal:string;pin:string;receipt:string}>;
type Preparation=Omit<Authority,"receipt">&{plan:Plan;readNext:(path:string)=>string;readPrevious?:(path:string)=>Promise<Uint8Array|undefined>};
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const hex=/^[0-9a-f]{64}$/u;
const missing=(error:unknown)=>(error as NodeJS.ErrnoException).code==="ENOENT";
const checked=(path:string)=>{assert.ok(Buffer.byteLength(path)<=256,path);return path;};

async function directory(path:string){
 const absolute=resolve(path);
 assert.equal(await realpath(absolute),absolute);
 const info=await lstat(absolute);
 assert.ok(info.isDirectory(),absolute);
 return info;
}

async function current(path:string):Promise<{bytes:Buffer;mode:number}|undefined>{
 try{
  const stat=await lstat(checked(path));
  assert.ok(stat.isFile()&&await realpath(path)===path,"Expected a regular source file "+path);
  return {bytes:await readFile(path),mode:stat.mode&0o777};
 }catch(error){if(!missing(error))throw error;}
}

async function write(path:string,bytes:Buffer,mode=0o600){
 const handle=await open(checked(path),"wx",mode);
 try{await handle.writeFile(bytes);await handle.chmod(mode);await handle.sync();}finally{await handle.close();}
}

async function syncDirectory(path:string){
 if(process.platform==="win32")return;
 const handle=await open(path,"r");
 try{await handle.sync();}finally{await handle.close();}
}

function planBytes(plan:Plan){return Buffer.from(JSON.stringify(plan,null,2)+"\n");}
function paths(root:string,plan:Plan,pin:string){
 assert.equal(hash(planBytes(plan)),pin);
 assert.equal(plan.version,1);
 assert.match(plan.scope,/^ifc-standalone-[a-z0-9-]+$/u);
 assert.ok(plan.files.length>0&&plan.files.length<=128);
 const used=new Set<string>();
 return plan.files.map((entry,index)=>{
  const pieces=entry.file.split(/[/\\]/u);
  assert.ok(pieces.every(s=>s!==""&&s!=="."&&s!==".."&&!s.includes(":")&&!s.includes("\0")));
  assert.ok(entry.before===null||hex.test(entry.before));assert.match(entry.after,hex);
  assert.notEqual(entry.before,entry.after);
  assert.ok(Number.isSafeInteger(entry.bytes)&&entry.bytes>0&&entry.bytes<=8*1024*1024);
  const target=checked(join(root,...pieces)),key=target.normalize("NFC").toLowerCase();
  assert.ok(!used.has(key),"Duplicate publication source path");used.add(key);
  return {entry,target,index};
 });
}

/** 📝 Saves the verified preimages and postimages of a source publication. */
export async function prepareIfcSourceJournal(input:Preparation):Promise<Authority>{
 const root=resolve(input.root),journal=resolve(input.journal),parent=dirname(journal);
 const [base,destination]=await Promise.all([directory(root),directory(parent)]);
 assert.equal(base.dev,destination.dev,"Source journal must share the source filesystem");
 assert.equal(await lstat(journal).catch(error=>{if(!missing(error))throw error;}),undefined);
 const references=paths(root,input.plan,input.pin);
 const temp=await mkdtemp(checked(join(parent,"ifc-source-new-")));
 try{
  for(const {entry,target,index} of references){
   assert.equal((await directory(dirname(target))).dev,base.dev);
   const from=await current(target),next=Buffer.from(input.readNext(entry.file));
   const live=from?hash(from.bytes):null;
   const previous=live===entry.after&&input.readPrevious?await input.readPrevious(entry.file):from?.bytes;
   assert.equal(previous?hash(previous):null,entry.before,"Changed predecessor "+entry.file);
   assert.equal(hash(next),entry.after);
   assert.equal(next.length,entry.bytes);
   if(previous)await write(join(temp,index+"-before"),Buffer.from(previous));
   await write(join(temp,index+"-next"),next);
  }
  const bytes=Buffer.from(JSON.stringify({version:1,root,journal,pin:input.pin,plan:input.plan})+"\n");
  await write(join(temp,"source.json"),bytes);
  await syncDirectory(temp);
  await rename(temp,journal);
  await syncDirectory(parent);
  return {root,journal,pin:input.pin,receipt:hash(bytes)};
 }finally{await rm(temp,{recursive:true,force:true});}
}

/** 🔐 Reads exact source states and admits only the pinned preimage or postimage. */
export async function inspectIfcSourceJournal(authority:Authority){
 const {root,journal,pin,receipt}=authority;
 const [base,saved]=await Promise.all([directory(root),directory(journal)]);
 assert.equal(base.dev,saved.dev);
 const raw=await current(join(journal,"source.json"));
 assert.ok(raw&&hash(raw.bytes)===receipt);
 const meta=JSON.parse(raw.bytes.toString("utf8")) as {version:number;root:string;journal:string;pin:string;plan:Plan};
 assert.deepEqual(meta,{version:1,root,journal,pin,plan:meta.plan});
 const rows=[];
 for(const {entry,target,index} of paths(root,meta.plan,pin)){
  assert.equal((await directory(dirname(target))).dev,base.dev);
  const previous=await current(join(journal,index+"-before")),next=await current(join(journal,index+"-next"));
  assert.equal(previous?hash(previous.bytes):null,entry.before);
  assert.ok(next&&hash(next.bytes)===entry.after&&next.bytes.length===entry.bytes);
  const live=await current(target),liveHash=live?hash(live.bytes):null;
  assert.ok(liveHash===entry.before||liveHash===entry.after,"Source publication found unowned live bytes "+entry.file);
  const scratch=checked(join(journal,index+"-pending")),pending=await current(scratch);
  assert.ok(!pending||pending.bytes.length<=next.bytes.length&&pending.bytes.equals(next.bytes.subarray(0,pending.bytes.length)),"Source publication found unowned pending bytes "+entry.file);
  rows.push({entry,target,scratch,pending:!!pending,prior:previous?.bytes,next:next.bytes,live:liveHash,mode:live?.mode});
 }
 return rows;
}

/** 🔄 Installs dependencies first and respects the managed release owner's fence before each write. */
export async function resumeIfcSourceJournal(authority:Authority,fence:()=>Promise<void>,onStep?:(file:string)=>void|Promise<void>){
 const rows=await inspectIfcSourceJournal(authority);
 let changed=0;
 for(const row of rows.sort((a,b)=>Number(a.entry.before!==null)-Number(b.entry.before!==null))){
  await fence();
  await directory(dirname(row.target));
  const live=await current(row.target);
  assert.equal(live?hash(live.bytes):null,row.live,"Source changed before write "+row.entry.file);
  if(row.pending)await unlink(row.scratch);
  if(row.live===row.entry.after)continue;
  await write(row.scratch,row.next,row.mode??0o644);
  const last=await current(row.target);
  assert.equal(last?hash(last.bytes):null,row.live,"Source changed before installation "+row.entry.file);
  if(row.live===null){await link(row.scratch,row.target);await unlink(row.scratch);}
  else await rename(row.scratch,row.target);
  await syncDirectory(dirname(row.target));
  await syncDirectory(authority.journal);
  changed++;
  await onStep?.(row.entry.file);
 }
 const complete=await inspectIfcSourceJournal(authority);
 assert.ok(complete.every(row=>row.live===row.entry.after&&!row.pending));
 return {changed,files:complete.length};
}
