/** 🔐️ Recoverable, destination-serialized Pages publication. */
import {createHash} from "node:crypto";
import {closeSync,constants,copyFileSync,cpSync,existsSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,rmSync,rmdirSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {basename,dirname,join,relative,isAbsolute,sep,resolve} from "node:path";
import {nativeStatfsV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📐️statfs/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {durableRename,fsyncDirectory,fsyncFile} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧹️normalization/💾️durable-journal/🟦️.ts";

type Image = {hash:string;mode:number;size:number};
type Row = {name:string;slot:string;old:Image;next:Image};
type Tree = {name:string;slot:string;next:Image};
type Journal = {version:1;site:string;candidate:string;state:"prepared"|"committed";files:Row[];trees:Tree[]};
type Probe = (phase:string)=>void|Promise<void>;
type VolumeSpace = Readonly<{bsize: bigint; bavail: bigint}>;

const exists=(p:string)=>lstatSync(p,{throwIfNoEntry:false})!==undefined;
const name=(value:string)=>{if(!value||value==="."||value===".."||value.startsWith(".")||/[\\/\0:]/u.test(value))throw Error("Unsafe Pages transaction name");return value;};
const same=(a:Image,b:Image)=>a.hash===b.hash&&a.mode===b.mode&&a.size===b.size;
function image(path:string):Image {
 const stat=lstatSync(path);if(!stat.isFile()&&!stat.isDirectory())throw Error("Nonregular Pages transaction path: "+path);
 const hash=createHash("sha256"),mode=stat.mode&0o777,size=stat.isFile()?stat.size:0;
 if(stat.isFile()) {const fd=openSync(path,"r"),buffer=Buffer.alloc(65536);try{for(;;){const count=readSync(fd,buffer,0,buffer.length,null);if(!count)break;hash.update(buffer.subarray(0,count));}}finally{closeSync(fd);}}
 else for(const child of readdirSync(path).sort()){const part=image(join(path,child));hash.update(JSON.stringify([child,part])+"\n");}
 return {hash:hash.digest("hex"),mode,size};
}
function pathLimit(path:string):void {if(path.length>256||[...path].length>256)throw Error("Pages transaction path exceeds 256 characters: "+path);}
function allocationBlocks(bytes: bigint, blockSize: bigint): bigint {
 return bytes === 0n ? 1n : (bytes + blockSize - 1n) / blockSize;
}

function preflight(source: string, targets: string[], blockSize: bigint): bigint {
 pathLimit(source);
 for (const target of targets) pathLimit(target);
 const stat = lstatSync(source, {bigint: true});
 if (stat.isFile()) return allocationBlocks(stat.size, blockSize);
 if (!stat.isDirectory()) throw Error("Nonregular Pages transaction path: " + source);
 let blocks = 1n;
 for (const child of readdirSync(source)) {
  blocks += preflight(join(source, child), targets.map(target => join(target, child)), blockSize);
 }
 return blocks;
}
function syncTree(path:string):void {const stat=lstatSync(path);if(stat.isDirectory()){for(const child of readdirSync(path))syncTree(join(path,child));fsyncDirectory(path);}else if(stat.isFile())fsyncFile(path);else throw Error("Nonregular Pages transaction path: "+path);}
function save(path:string,journal:Journal):void {const next=join(path,"journal.next");writeFileSync(next,JSON.stringify(journal)+"\n",{flag:"wx"});fsyncFile(next);durableRename(next,join(path,"journal.json"));}
function readJournal(path:string,site:string):Journal {
 if(!lstatSync(path).isFile())throw Error("Nonregular Pages journal record");
 const value=JSON.parse(readFileSync(path,"utf8")) as Journal;
 if(value.version!==1||value.site!==site||typeof value.candidate!=="string"||!["prepared","committed"].includes(value.state)||!Array.isArray(value.files)||!Array.isArray(value.trees))throw Error("Invalid Pages transaction journal");
 const names=new Set<string>(),slots=new Set<string>();for(const row of [...value.files,...value.trees]){name(row.name);if(!/^[ft][0-9]+$/u.test(row.slot)||names.has(row.name)||slots.has(row.slot))throw Error("Duplicate or invalid Pages transaction path");names.add(row.name);slots.add(row.slot);for(const data of [row.next,...("old" in row?[row.old]:[])])if(!data||!/^[a-f0-9]{64}$/u.test(data.hash)||!Number.isSafeInteger(data.mode)||!Number.isSafeInteger(data.size)||data.size<0)throw Error("Invalid Pages transaction image");}
 return value;
}
function removeOwned(path:string,site:string):void {
 if(!exists(path))return;
 if(!lstatSync(path).isDirectory())throw Error("Nonregular Pages cleanup path");
 const owner=join(path,".owner"),entries=readdirSync(path);
 if(!exists(owner)){if(entries.length)throw Error("Unowned Pages cleanup path: "+path);rmdirSync(path);fsyncDirectory(dirname(path));return;}
 if(!lstatSync(owner).isFile()||readFileSync(owner,"utf8")!==site)throw Error("Pages cleanup owner changed: "+path);
 for(const entry of entries)if(entry!==".owner")rmSync(join(path,entry),{recursive:true});
 fsyncDirectory(path);unlinkSync(owner);rmdirSync(path);fsyncDirectory(dirname(path));
}
function assertImage(path:string,expected:Image):void {if(!exists(path)||!same(image(path),expected))throw Error("Pages transaction image changed: "+path);}
function restoreActiveFile(site: string, transaction: string, old: string, row: Row, probe: (phase: string) => void): void {
 const installed = join(site, row.name);
 if (same(image(installed), row.old)) return;
 probe("before:restore:" + row.name);
 const restore = join(transaction, "restore-" + row.slot);
 if (exists(restore)) {
  if (!lstatSync(restore).isFile()) throw Error("Nonregular Pages rollback copy: " + restore);
  if (!same(image(restore), row.old)) unlinkSync(restore);
 }
 if (!exists(restore)) copyFileSync(join(old, row.slot), restore, constants.COPYFILE_EXCL);
 assertImage(restore, row.old);
 fsyncFile(restore);
 probe("after:prepare-restore:" + row.name);
 assertImage(restore, row.old);
 assertImage(installed, row.next);
 durableRename(restore, installed);
 probe("after:restore:" + row.name);
}

function recover(site:string,transaction:string,probe:(phase:string)=>void=()=>{},finishCommitted=false,completion?:string):Journal|null {
 if(!exists(transaction))return null;
 if(!lstatSync(transaction).isDirectory()||!lstatSync(join(transaction,"old")).isDirectory()||!lstatSync(join(transaction,"next")).isDirectory()||!lstatSync(join(transaction,"journal.json")).isFile())throw Error("Nonregular Pages journal custody");
 const owner=join(transaction,".owner");
 if(!exists(owner)||!lstatSync(owner).isFile()||readFileSync(owner,"utf8")!==site)throw Error("Pages rollback owner changed: "+transaction);
 const journal=readJournal(join(transaction,"journal.json"),site),old=join(transaction,"old"),next=join(transaction,"next");
 for(const row of journal.files){assertImage(join(old,row.slot),row.old);if(exists(join(next,row.slot)))assertImage(join(next,row.slot),row.next);const installed=join(site,row.name);if(!exists(installed))throw Error("Pages active file missing: "+row.name);const actual=image(installed);if(!same(actual,row.old)&&!same(actual,row.next))throw Error("Pages active file changed: "+row.name);if(journal.state==="committed"&&!same(actual,row.next))throw Error("Committed Pages file changed: "+row.name);}
 for(const row of journal.trees){const staged=join(next,row.slot),installed=join(site,row.name);if(exists(staged))assertImage(staged,row.next);if(exists(installed))assertImage(installed,row.next);if(exists(staged)===exists(installed))throw Error("Pages transaction tree custody changed: "+row.name);if(journal.state==="committed"&&!exists(installed))throw Error("Committed Pages tree missing: "+row.name);}
 if(journal.state==="prepared"){
  for(const row of [...journal.files].reverse())restoreActiveFile(site,transaction,old,row,probe);
  for (const row of [...journal.trees].reverse()) {
   const installed = join(site, row.name), staged = join(next, row.slot);
   if (!exists(installed)) continue;
   probe("before:restore:" + row.name);
   assertImage(installed, row.next);
   if (exists(staged)) throw Error("Pages rollback tree slot already exists: " + row.name);
   durableRename(installed, staged);
   probe("after:restore:" + row.name);
  }
  for(const row of journal.files)assertImage(join(site,row.name),row.old);
 }
 if(journal.state==="committed"){
  if(!finishCommitted)return journal;
  if(completion){
   if(exists(completion))readJournal(completion,site);
   const nextRecord=join(transaction,"complete.next");
   if(exists(nextRecord)){
    if(!lstatSync(nextRecord).isFile())throw Error("Nonregular Pages completion candidate");
    unlinkSync(nextRecord);
   }
   copyFileSync(join(transaction,"journal.json"),nextRecord);
   fsyncFile(nextRecord);
   durableRename(nextRecord,completion);
  }
 }
 probe("before:retire");const retired=join(dirname(transaction),"d-"+basename(transaction).slice(2));if(exists(retired))throw Error("Pages retired cleanup already exists");durableRename(transaction,retired);probe("after:retire");removeOwned(retired,site);return null;
}
export async function withPagesTransaction<T>(input:string,body:(transaction:{recover:(probe?:(phase:string)=>void)=>Journal|null;lastCommitted:()=>Journal|null;finishCommitted:()=>void;install:(candidate:string,trees:string[],files:string[],validate:(phase:"before"|"after")=>void|Promise<void>,checkpoint?:Probe)=>Promise<void>})=>Promise<T>,options:{rememberCompletion?:boolean;volumeSpace?:(parent:string)=>VolumeSpace}={}):Promise<T>{
 const site=realpathSync(input);if(!statSync(site).isDirectory())throw Error("Pages destination must be a directory");
 const parent=resolve(import.meta.dir,"../../../../🌙️12/☀️29/BEM/🗑️generated/p"),key=createHash("sha256").update(site).digest("base64url").slice(0,16),transaction=join(parent,"t-"+key),leases=join(parent,"leases");
 mkdirSync(parent,{recursive:true});if(statSync(parent).dev!==statSync(site).dev)throw Error("Pages transaction journal and destination must share a filesystem");
 const controller=new AbortController(),lease=await acquireResourceLease({directory:leases,resource:"pages-release:"+site,mode:"exclusive",signal:controller.signal});
 try{
  const preparation=join(parent,"p-"+key),retired=join(parent,"d-"+key);
  const completion=options.rememberCompletion?join(parent,"c-"+key+".json"):undefined;
  if(completion)pathLimit(completion);
  const lastCommitted=()=>{
   if(!completion||!exists(completion))return null;
   const record=readJournal(completion,site);
   if(record.state!=="committed")throw Error("Pages completion record is not committed");
   return record.files.every(row=>{
    const installed=join(site,row.name);
    return exists(installed)&&lstatSync(installed).isFile()&&same(image(installed),row.next);
   })?record:null;
  };
  removeOwned(preparation,site);removeOwned(retired,site);
  return await body({recover:probe=>recover(site,transaction,probe),lastCommitted,finishCommitted:()=>{const held=recover(site,transaction);if(!held||held.state!=="committed")throw Error("Committed Pages journal required");recover(site,transaction,undefined,true,completion);},install:async(input,trees,files,validate,checkpoint=()=>{})=>{
  if(exists(transaction))throw Error("Recover the Pages transaction before staging");
  const candidate=realpathSync(input);if(statSync(candidate).dev!==statSync(parent).dev)throw Error("Pages candidate and journal must share a filesystem");const distance=relative(site,candidate),reverse=relative(candidate,site),inside=(v:string)=>v===""||(v!==".."&&!v.startsWith(".."+sep)&&!isAbsolute(v));if(inside(distance)||inside(reverse))throw Error("Pages candidate and destination must be separate");const names=[...trees,...files];names.forEach(name);if(new Set(names).size!==names.length)throw Error("Duplicate Pages transaction name");
  const temp=preparation,old=join(temp,"old"),next=join(temp,"next");let published=false;
  try{
   const {bsize: blockSize, bavail: availableBlocks} = options.volumeSpace?.(parent) ?? await nativeStatfsV1(parent, {bigint: true, fresh: true});
   if (blockSize <= 0n || availableBlocks < 0n) throw Error("Invalid Pages staging volume capacity");
   let copyBlocks = 0n, restoreBlocks = 0n;
   for (const [index, tree] of trees.entries()) {
    copyBlocks += preflight(join(candidate, tree), [join(site, tree), join(next, "t" + index), join(transaction, "next", "t" + index)], blockSize);
   }
   for (const [index, file] of files.entries()) {
    const slot = "f" + index;
    pathLimit(join(transaction, "restore-" + slot));
    copyBlocks += preflight(join(candidate, file), [join(site, file), join(next, slot), join(transaction, "next", slot)], blockSize);
    const backupBlocks = preflight(join(site, file), [join(old, slot), join(transaction, "old", slot)], blockSize);
    copyBlocks += backupBlocks;
    if (backupBlocks > restoreBlocks) restoreBlocks = backupBlocks;
   }
   for(const leaf of ["journal.json","journal.next","complete.next"])for(const dir of [temp,transaction])pathLimit(join(dir,leaf));
   const largestImage = {hash: "0".repeat(64), mode: 0o777, size: Number.MAX_SAFE_INTEGER};
   const largestJournal: Journal = {
    version: 1, site, candidate, state: "committed",
    files: files.map((name, index) => ({name, slot: "f" + index, old: largestImage, next: largestImage})),
    trees: trees.map((name, index) => ({name, slot: "t" + index, next: largestImage})),
   };
   const journalBlocks = allocationBlocks(BigInt(Buffer.byteLength(JSON.stringify(largestJournal) + "\n")), blockSize);
   const preparationBlocks = 3n + allocationBlocks(BigInt(Buffer.byteLength(site)), blockSize);
   const requiredBlocks = copyBlocks + preparationBlocks + 2n * journalBlocks + restoreBlocks;
   if (availableBlocks < requiredBlocks) {
    throw Error(`Pages staging needs ${requiredBlocks * blockSize} bytes with ${availableBlocks * blockSize} bytes available`);
   }
   mkdirSync(temp);writeFileSync(join(temp,".owner"),site,{flag:"wx"});fsyncFile(join(temp,".owner"));fsyncDirectory(temp);fsyncDirectory(parent);await checkpoint("after:prepare-owner");
   mkdirSync(old);mkdirSync(next);
   const journal:Journal={version:1,site,candidate,state:"prepared",files:[],trees:[]};
   for(const [index,tree] of trees.entries()){const slot="t"+index,source=join(candidate,tree);if(exists(join(site,tree)))throw Error("Pages tree already exists: "+tree);const expected=image(source);cpSync(source,join(next,slot),{recursive:true,errorOnExist:true,force:false});assertImage(join(next,slot),expected);journal.trees.push({name:tree,slot,next:expected});}
   for(const [index,file] of files.entries()){const slot="f"+index,original=join(site,file),source=join(candidate,file),before=image(original),after=image(source);if(!lstatSync(original).isFile()||!lstatSync(source).isFile())throw Error("Pages active files must be regular");copyFileSync(original,join(old,slot));copyFileSync(source,join(next,slot));assertImage(join(old,slot),before);assertImage(join(next,slot),after);journal.files.push({name:file,slot,old:before,next:after});}
   syncTree(old);syncTree(next);save(temp,journal);fsyncDirectory(temp);durableRename(temp,transaction);published=true;
   await validate("before");
   for(const row of journal.files){assertImage(join(site,row.name),row.old);assertImage(join(transaction,"old",row.slot),row.old);assertImage(join(transaction,"next",row.slot),row.next);}
   for(const row of journal.trees){assertImage(join(transaction,"next",row.slot),row.next);if(exists(join(site,row.name)))throw Error("Pages tree appeared: "+row.name);}
   for (const row of journal.trees) {
    await checkpoint("before:" + row.name);
    const staged = join(transaction, "next", row.slot), installed = join(site, row.name);
    assertImage(staged, row.next);
    if (exists(installed)) throw Error("Pages tree appeared: " + row.name);
    durableRename(staged, installed);
    await checkpoint("after:" + row.name);
   }
   for (const row of journal.files) {
    await checkpoint("before:" + row.name);
    const staged = join(transaction, "next", row.slot), installed = join(site, row.name);
    assertImage(staged, row.next);
    assertImage(installed, row.old);
    durableRename(staged, installed);
    await checkpoint("after:" + row.name);
   }
   await checkpoint("before:commit");
   await validate("after");
   for (const row of [...journal.files, ...journal.trees]) {
    const staged = join(transaction, "next", row.slot);
    if (exists(staged)) throw Error("Pages transaction still holds an installed image: " + row.name);
    assertImage(join(site, row.name), row.next);
   }
   journal.state = "committed";
   save(transaction, journal);
   await checkpoint("after:commit");
   recover(site, transaction, undefined, true, completion);
  }catch(error){if(published)try{recover(site,transaction);}catch(failure){throw new AggregateError([error,failure],"Pages recovery refused; journal retained at "+transaction);}throw error;}finally{if(!published&&exists(temp))removeOwned(temp,site);}
 }});}finally{lease.release();}
}
