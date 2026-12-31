import{createHash,randomBytes}from"node:crypto";
import{chmodSync,closeSync,constants,copyFileSync,existsSync,fsyncSync,lstatSync,utimesSync,mkdirSync,openSync,readdirSync,readFileSync,readSync,renameSync,rmSync,statSync,writeFileSync,writeSync}from"node:fs";
import{dirname,join,resolve}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>;
export type StateLanguageV1="en"|"de";
export interface ManifestFileV1{readonly path:string;readonly sha256:string;readonly size:number;readonly imports:Readonly<Record<string,string>>}
export interface HeldV1{readonly path:string;readonly live:string;readonly proven:string}
export interface ManifestV1{readonly version:1;readonly root:string;readonly entry:string;readonly files:readonly ManifestFileV1[]}
export interface StateV1{readonly version:1;readonly atMs:number;readonly entries:readonly Readonly<{entry:string;digest:string}>[]}
export const sha256V1=(value:Uint8Array|string):string=>createHash("sha256").update(value).digest("hex");

/** 🔤️ Orders two names by their UTF-8 bytes, the order the capture, the loader and the native materializer all use (UTF-16 order differs for characters beyond the basic plane). */
export const byteOrderV1=(a:string,b:string):number=>Buffer.compare(Buffer.from(a),Buffer.from(b));
/** 🔤️ The canonical text of a manifest: files sorted by path, keys in schema order; its sha256 is the digest of the entry. */
export function manifestTextV1(manifest:ManifestV1):string{
 return JSON.stringify({version:1,root:manifest.root,entry:manifest.entry,files:[...manifest.files].sort((a,b)=>byteOrderV1(a.path,b.path)).map(f=>({path:f.path,sha256:f.sha256,size:f.size,imports:Object.fromEntries(Object.entries(f.imports).sort(([a],[b])=>byteOrderV1(a,b)))}))});
}
export const manifestDigestV1=(manifest:ManifestV1):string=>sha256V1(manifestTextV1(manifest));
export const stateDigestV1=(state:StateV1):string=>sha256V1(JSON.stringify([...state.entries].sort((a,b)=>a.entry<b.entry?-1:1).map(row=>[row.entry,row.digest])));

/** 🗃️ The read-only content store: a file is stored once by the sha256 of its bytes, in a directory nobody writes in place. */
export class ContentStoreV1{
 readonly directory:string;
 constructor(directory:string){this.directory=directory;}
 private path(sha:string):string{return join(this.directory,policy.contents,sha.slice(0,policy.fanout),sha);}
 has(sha:string):boolean{try{return statSync(this.path(sha)).isFile();}catch{return false;}}
 /** 📥️ Stores bytes once: written to a private temporary file, hashed, flushed, made read-only and renamed into place; an existing content is kept (never overwritten) and its modification time is renewed, so the quiet time of the collection counts from the last writer that needed it; a crash leaves only a temporary file that `sweep` removes. Answers the bytes written. */
 put(sha:string,bytes:Uint8Array,crash?:(step:string)=>void):number{
  if(sha256V1(bytes)!==sha)throw Object.assign(Error("The bytes do not match "+sha),{code:"SEMIO_CONTENT_MISMATCH"});
  if(this.has(sha)){const now=new Date();try{utimesSync(this.path(sha),now,now);}catch{}return 0;}
  const target=this.path(sha),temporary=join(this.directory,policy.contents,".tmp",process.pid+"-"+randomBytes(6).toString("hex"));
  mkdirSync(dirname(temporary),{recursive:true});mkdirSync(dirname(target),{recursive:true});
  const fd=openSync(temporary,constants.O_WRONLY|constants.O_CREAT|constants.O_EXCL,0o600);
  try{writeSync(fd,bytes);crash?.("written");fsyncSync(fd);}finally{closeSync(fd);}
  chmodSync(temporary,0o444);crash?.("flushed");renameSync(temporary,target);crash?.("renamed");
  return bytes.byteLength;
 }
 /** 🔎️ Reads a content and checks its hash on every use; a content that does not match is removed and refused. */
 read(sha:string):Buffer{
  const bytes=readFileSync(this.path(sha));
  if(sha256V1(bytes)!==sha){rmSync(this.path(sha),{force:true});throw Object.assign(Error("The stored content "+sha+" does not match its hash"),{code:"SEMIO_CONTENT_CORRUPT",sha});}
  return bytes;
 }
 /** 📄️ A writable copy that shares no inode with the store: a clone (copy on write) where the file system has them, else a real copy; a hard link is never made. The copy is verified against the hash. */
 materialize(sha:string,destination:string):"clone"|"copy"{
  mkdirSync(dirname(destination),{recursive:true});rmSync(destination,{force:true});
  let how:"clone"|"copy"="clone";
  try{copyFileSync(this.path(sha),destination,constants.COPYFILE_FICLONE_FORCE);}catch{how="copy";copyFileSync(this.path(sha),destination);}
  chmodSync(destination,0o644);
  if(sha256V1(readFileSync(destination))!==sha){rmSync(destination,{force:true});throw Object.assign(Error("The copy of "+sha+" does not match"),{code:"SEMIO_CONTENT_CORRUPT",sha});}
  if(lstatSync(destination).nlink!==1)throw Error("A copy must not be a hard link");
  return how;
 }
 list():string[]{const out:string[]=[],base=join(this.directory,policy.contents);if(!existsSync(base))return out;for(const bucket of readdirSync(base))if(/^[0-9a-f]{2}$/u.test(bucket))for(const sha of readdirSync(join(base,bucket)))out.push(sha);return out;}
 remove(sha:string):void{rmSync(this.path(sha),{force:true});}
 sweep():number{const tmp=join(this.directory,policy.contents,".tmp");if(!existsSync(tmp))return 0;const names=readdirSync(tmp);for(const name of names)rmSync(join(tmp,name),{force:true});return names.length;}
}

/** 🧭️ Whether a command's own sources are unaffected by a newer state: every entry it needs has the same manifest digest in both. */
export function ownSourcesUnaffectedV1(needed:readonly string[],running:StateV1,next:StateV1):boolean{
 const digest=(state:StateV1,entry:string)=>state.entries.find(row=>row.entry===entry)?.digest;
 return needed.length>0&&needed.every(entry=>{const a=digest(running,entry);return a!==undefined&&a===digest(next,entry);});
}
export function stateLineV1(language:StateLanguageV1,key:string,values:Readonly<Record<string,string|number>>):string{
 return Object.entries(values).reduce((text,[name,value])=>text.replaceAll("{"+name+"}",String(value)),texts[key]![language]);
}

const aliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as{code?:string}).code==="EPERM";}};
/** 🎫️ A lease on contents a running process reads: a file beside the store that names the contents and the owner; the collection keeps what a live lease names, and a lease whose owner is gone or that outlived `maximumMilliseconds` protects nothing. Returns the release. */
export function leaseContentsV1(store:ContentStoreV1,shas:Iterable<string>,now:number,pid=process.pid):()=>void{
 const file=join(store.directory,"leases",pid+"."+randomBytes(6).toString("hex")+".json");
 mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify({version:1,pid,atMs:now,shas:[...shas]}));
 return()=>rmSync(file,{force:true});
}
/** 🛡️ The contents the live leases of a store protect; dead and expired leases are removed on the way. */
export function leasedContentsV1(store:ContentStoreV1,now:number,maximumMilliseconds:number):ReadonlySet<string>{
 const kept=new Set<string>(),base=join(store.directory,"leases");let names:string[];try{names=readdirSync(base);}catch{return kept;}
 for(const name of names){
  const file=join(base,name);let lease:{pid?:unknown;atMs?:unknown;shas?:unknown}|undefined;
  try{lease=JSON.parse(readFileSync(file,"utf8"));}catch{}
  const live=lease!==undefined&&Number.isSafeInteger(lease.pid)&&typeof lease.atMs==="number"&&now-lease.atMs<maximumMilliseconds&&aliveV1(lease.pid as number)&&Array.isArray(lease.shas);
  if(!live){rmSync(file,{force:true});continue;}
  for(const sha of lease!.shas as unknown[])if(typeof sha==="string")kept.add(sha);
 }
 return kept;
}
/** 📌️ Names the contents a long-lived consumer needs (an implementation a build tool published for its actions): one file per name, replaced whole by the next publication of the same name, so only the latest version of each consumer is kept. */
export function pinContentsV1(store:ContentStoreV1,name:string,shas:Iterable<string>,now:number):void{
 const file=join(store.directory,"roots",name.replace(/[^A-Za-z0-9._-]/gu,"_")+".json"),temporary=file+"."+process.pid+".tmp";
 mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,name,atMs:now,shas:[...shas]}));renameSync(temporary,file);
}
/** 📌️ The contents every pin of a store names. */
export function pinnedContentsV1(store:ContentStoreV1):ReadonlySet<string>{
 const kept=new Set<string>(),base=join(store.directory,"roots");let names:string[];try{names=readdirSync(base);}catch{return kept;}
 for(const name of names){if(!name.endsWith(".json"))continue;try{for(const sha of (JSON.parse(readFileSync(join(base,name),"utf8")) as{shas:unknown[]}).shas)if(typeof sha==="string")kept.add(sha);}catch{}}
 return kept;
}
/** 🧹️ Removes every content that no kept manifest and no live lease names and that has been quiet for `quietMilliseconds` (a writer stores contents before the manifest that names them, so a fresh content is never taken); answers the count and the bytes. */
export function collectContentsV1(store:ContentStoreV1,named:ReadonlySet<string>,leased:ReadonlySet<string>,now:number,quietMilliseconds:number):Readonly<{removed:number;bytes:number}>{
 let removed=0,bytes=0;
 for(const sha of store.list()){
  if(named.has(sha)||leased.has(sha))continue;
  try{const facts=statSync(join(store.directory,policy.contents,sha.slice(0,policy.fanout),sha));if(now-facts.mtimeMs<quietMilliseconds)continue;store.remove(sha);removed++;bytes+=facts.size;}catch{}
 }
 return{removed,bytes};
}
/** 🧾️ The contents a manifest text names. */
export function manifestContentsV1(text:string):readonly string[]{
 const manifest=JSON.parse(text) as ManifestV1;
 return manifest.files.map(file=>file.sha256);
}
/** 🪙️ Adds to `into` every content a manifest file names (`sha256` of a file, `proven` of a held one), reading it through the one `buffer` of the caller: a collection over every manifest of a store holds that buffer and the names, never the texts (a text per manifest, kept alive by the substrings cut out of it, is what made a promotion hold gigabytes). Each name is decoded on its own.
 * @see ./🧪️tests/🟦️.py the oracle */
export function namedContentsOfFileV1(file:string,buffer:Buffer,into:Set<string>):void{
 const needles=['"sha256":"','"proven":"'].map(text=>Buffer.from(text,"latin1")),longest=Math.max(...needles.map(needle=>needle.length))+65;
 if(buffer.length<=longest)throw Error("Manifest scan buffer too small");
 const handle=openSync(file,"r");
 try{
  let held=0;
  for(let read=readSync(handle,buffer,held,buffer.length-held,null);read>0;read=readSync(handle,buffer,held,buffer.length-held,null)){
   const view=buffer.subarray(0,held+read);
   for(const needle of needles)for(let at=view.indexOf(needle);at>=0;at=view.indexOf(needle,at+needle.length)){
    const start=at+needle.length;
    if(view[start+64]!==34)continue;
    const name=view.toString("latin1",start,start+64);
    if(/^[0-9a-f]{64}$/u.test(name))into.add(name);
   }
   held=Math.min(view.length,longest);
   buffer.copyWithin(0,view.length-held,view.length);
  }
 }finally{closeSync(handle);}
}
/** 📍️ Where the bytes of one content live below a store directory. */
export const contentPathV1=(directory:string,sha:string):string=>join(directory,policy.contents,sha.slice(0,policy.fanout),sha);
/** 📍️ The directory that holds every sealed entry and the contents below a workspace; it equals the cache directory of the sealed policy (a law compares the two), and this leaf lets a build tool name it without importing the sealed store. */
export const contentStoreDirectoryV1=(workspace:string):string=>join(resolve(workspace),...policy.store.split("/"));
