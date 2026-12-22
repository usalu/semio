import{createHash,randomBytes}from"node:crypto";
import{chmodSync,closeSync,constants,copyFileSync,existsSync,fsyncSync,lstatSync,mkdirSync,openSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeSync}from"node:fs";
import{dirname,join}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>;
export type StateLanguageV1="en"|"de";
export interface ManifestFileV1{readonly path:string;readonly sha256:string;readonly size:number;readonly imports:Readonly<Record<string,string>>}
export interface HeldV1{readonly path:string;readonly live:string;readonly proven:string}
export interface ManifestV1{readonly version:1;readonly root:string;readonly entry:string;readonly files:readonly ManifestFileV1[];readonly held:readonly HeldV1[]}
export interface StateV1{readonly version:1;readonly atMs:number;readonly entries:readonly Readonly<{entry:string;digest:string}>[]}
export const sha256V1=(value:Uint8Array|string):string=>createHash("sha256").update(value).digest("hex");

/** 🔤️ The canonical text of a manifest: files sorted by path, keys in schema order; its sha256 is the digest of the entry. */
export function manifestTextV1(manifest:ManifestV1):string{
 return JSON.stringify({version:1,root:manifest.root,entry:manifest.entry,files:[...manifest.files].sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0).map(f=>({path:f.path,sha256:f.sha256,size:f.size,imports:Object.fromEntries(Object.entries(f.imports).sort(([a],[b])=>a<b?-1:a>b?1:0))})),held:[...manifest.held].sort((a,b)=>a.path<b.path?-1:1)});
}
export const manifestDigestV1=(manifest:ManifestV1):string=>sha256V1(manifestTextV1(manifest));
export const stateDigestV1=(state:StateV1):string=>sha256V1(JSON.stringify([...state.entries].sort((a,b)=>a.entry<b.entry?-1:1).map(row=>[row.entry,row.digest])));

/** 🗃️ The read-only content store: a file is stored once by the sha256 of its bytes, in a directory nobody writes in place. */
export class ContentStoreV1{
 constructor(readonly directory:string){}
 private path(sha:string):string{return join(this.directory,policy.contents,sha.slice(0,policy.fanout),sha);}
 has(sha:string):boolean{try{return statSync(this.path(sha)).isFile();}catch{return false;}}
 /** 📥️ Stores bytes once: written to a private temporary file, hashed, flushed, made read-only and renamed into place; an existing content is kept (never overwritten); a crash leaves only a temporary file that `sweep` removes. Answers the bytes written. */
 put(sha:string,bytes:Uint8Array,crash?:(step:string)=>void):number{
  if(sha256V1(bytes)!==sha)throw Object.assign(Error("The bytes do not match "+sha),{code:"SEMIO_CONTENT_MISMATCH"});
  if(this.has(sha))return 0;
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
 list():string[]{const out:string[]=[],base=join(this.directory,policy.contents);if(!existsSync(base))return out;for(const bucket of readdirSync(base))if(bucket!==".tmp")for(const sha of readdirSync(join(base,bucket)))out.push(sha);return out;}
 remove(sha:string):void{rmSync(this.path(sha),{force:true});}
 sweep():number{const tmp=join(this.directory,policy.contents,".tmp");if(!existsSync(tmp))return 0;const names=readdirSync(tmp);for(const name of names)rmSync(join(tmp,name),{force:true});return names.length;}
}

export interface CapturedEntryV1{readonly manifest:ManifestV1;readonly bytes:(sha:string)=>Uint8Array}
export interface StateEventV1{readonly step:"capture"|"validate"|"write"|"commit"|"collect";readonly done:number;readonly total:number;readonly milliseconds:number;readonly entry?:number;readonly entries?:number}
export interface StatePortsV1{
 readonly validate:(path:string,bytes:Uint8Array)=>string|undefined;
 readonly event:(event:StateEventV1)=>void;
 readonly now:()=>number;
 readonly crash?:(step:string)=>void;
}
/** 📥️ Stores the contents of one entry that the store does not hold yet: each is read once (`entry.bytes`), validated once and written once; `seen` makes the work of the next entry skip what this one handled. A refused content is named by its first path and is not stored. Memory is one content in flight. */
export function storeEntryContentsV1(store:ContentStoreV1,entry:CapturedEntryV1,seen:Set<string>,ports:StatePortsV1,signal:AbortSignal):Readonly<{written:number;validated:number;stored:number;rows:readonly string[]}>{
 let written=0,validated=0,stored=0;const rows:string[]=[];
 for(const file of entry.manifest.files){
  if(seen.has(file.sha256))continue;seen.add(file.sha256);signal.throwIfAborted();
  if(store.has(file.sha256))continue;
  const bytes=entry.bytes(file.sha256),problem=ports.validate(file.path,bytes);validated++;
  if(problem!==undefined){rows.push(file.path+": "+problem);continue;}
  written+=store.put(file.sha256,bytes,ports.crash);stored++;
 }
 return{written,validated,stored,rows};
}
/** 🧾️ Publishes manifests and then the state, last and atomically: a crash at any step leaves the previous complete state and only unreferenced contents. */
export function commitStateV1(store:ContentStoreV1,manifests:readonly ManifestV1[],ports:StatePortsV1,signal:AbortSignal):Readonly<{state:string;written:number}>{
 let written=0;
 for(const manifest of manifests){
  signal.throwIfAborted();
  const text=manifestTextV1(manifest),digest=sha256V1(text),file=join(store.directory,policy.manifests,digest+".json");
  if(!existsSync(file)){mkdirSync(dirname(file),{recursive:true});const tmp=file+"."+process.pid+".tmp";const fd=openSync(tmp,"w",0o600);try{writeSync(fd,text);fsyncSync(fd);}finally{closeSync(fd);}ports.crash?.("manifest-written");renameSync(tmp,file);written+=text.length;}
 }
 signal.throwIfAborted();
 const state:StateV1={version:1,atMs:ports.now(),entries:manifests.map(m=>({entry:m.entry,digest:manifestDigestV1(m)}))},digest=stateDigestV1(state),file=join(store.directory,policy.states,digest+".json");
 mkdirSync(dirname(file),{recursive:true});const tmp=file+"."+process.pid+".tmp";const fd=openSync(tmp,"w",0o600);try{writeSync(fd,JSON.stringify(state));fsyncSync(fd);}finally{closeSync(fd);}
 ports.crash?.("state-written");renameSync(tmp,file);ports.crash?.("state-renamed");
 ports.event({step:"commit",done:manifests.length,total:manifests.length,milliseconds:0});
 return{state:digest,written:written+JSON.stringify(state).length};
}
/** 🚀️ One pass over every content of every entry, then the commit; see {@link storeEntryContentsV1} and {@link commitStateV1}. */
export function writeStateV1(store:ContentStoreV1,entries:readonly CapturedEntryV1[],ports:StatePortsV1,signal:AbortSignal):Readonly<{status:"written"|"refused"|"cancelled";state?:string;rows?:readonly string[];written:number;contents:number;validated:number}>{
 const seen=new Set<string>(),rows:string[]=[];let written=0,validated=0;
 try{
  for(const entry of entries){const out=storeEntryContentsV1(store,entry,seen,ports,signal);written+=out.written;validated+=out.validated;rows.push(...out.rows);}
  if(rows.length>0)return{status:"refused",rows,written,contents:seen.size,validated};
  const done=commitStateV1(store,entries.map(e=>e.manifest),ports,signal);
  return{status:"written",state:done.state,written:written+done.written,contents:seen.size,validated};
 }catch(error){if(signal.aborted)return{status:"cancelled",written,contents:seen.size,validated};throw error;}
}
/** 🧹️ The current pointer names one state; collection keeps that state and the states a running process leases, removes every other state, every manifest no kept state names and every content no kept manifest names. A content in use is by construction named by a kept manifest. */
export function collectStatesV1(store:ContentStoreV1,current:string,leased:ReadonlySet<string>):Readonly<{states:number;manifests:number;contents:number}>{
 const keep=new Set([current,...leased]),statesDir=join(store.directory,policy.states),manifestsDir=join(store.directory,policy.manifests);
 const names=existsSync(statesDir)?readdirSync(statesDir).filter(n=>n.endsWith(".json")).map(n=>n.slice(0,-5)):[];
 const liveManifests=new Set<string>();let states=0;
 for(const name of names){
  if(!keep.has(name)){rmSync(join(statesDir,name+".json"),{force:true});states++;continue;}
  for(const row of(JSON.parse(readFileSync(join(statesDir,name+".json"),"utf8")) as StateV1).entries)liveManifests.add(row.digest);
 }
 let manifests=0;const liveShas=new Set<string>();
 for(const name of existsSync(manifestsDir)?readdirSync(manifestsDir).filter(n=>n.endsWith(".json")):[]){
  const digest=name.slice(0,-5);
  if(!liveManifests.has(digest)){rmSync(join(manifestsDir,name),{force:true});manifests++;continue;}
  for(const file of(JSON.parse(readFileSync(join(manifestsDir,name),"utf8")) as ManifestV1).files)liveShas.add(file.sha256);
  for(const row of(JSON.parse(readFileSync(join(manifestsDir,name),"utf8")) as ManifestV1).held)liveShas.add(row.proven);
 }
 let contents=0;for(const sha of store.list())if(!liveShas.has(sha)){store.remove(sha);contents++;}
 return{states,manifests,contents};
}
/** 🧭️ Whether a command's own sources are unaffected by a newer state: every entry it needs has the same manifest digest in both. */
export function ownSourcesUnaffectedV1(needed:readonly string[],running:StateV1,next:StateV1):boolean{
 const digest=(state:StateV1,entry:string)=>state.entries.find(row=>row.entry===entry)?.digest;
 return needed.length>0&&needed.every(entry=>{const a=digest(running,entry);return a!==undefined&&a===digest(next,entry);});
}
export function stateLineV1(language:StateLanguageV1,key:string,values:Readonly<Record<string,string|number>>):string{
 return Object.entries(values).reduce((text,[name,value])=>text.replaceAll("{"+name+"}",String(value)),texts[key]![language]);
}
