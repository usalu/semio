import{createHash}from"node:crypto";
import{lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync}from"node:fs";
import{join,resolve}from"node:path";
import schema from"../../../🧬️schema/🔣️.json"with{type:"json"};

const closure=schema.policy.pins.closure;
const sha=(value:string)=>createHash("sha256").update(value).digest("hex");

/** 🧮️ One manifest the closure of a workspace rests on, as the requester or a worker reads it: a repository relative path (a directory listing carries the `ls:` marker of the manifest closure) and the digest of the content, `null` for an absent file. */
export type RemoteClosureEntryV1=Readonly<{path:string;digest:string|null}>;

type RecordV1=Readonly<{version:1;workspace:string;entries:readonly (RemoteClosureEntryV1&Readonly<{signature:string|null}>)[]}>;
const signatureOf=(path:string):string|null=>{try{const stat=lstatSync(path,{bigint:true});return`${stat.mtimeNs}:${stat.ctimeNs}:${stat.size}:${stat.ino}`;}catch{return null;}};
const hashFile=(path:string):string|null=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return null;}};
/** 📁️ The digest of a directory listing: sha256 of the sorted entry names as compact JSON (the one of the manifest closure); an absent directory lists nothing. A listing is no entry of the pin (untracked folders only one machine holds would make replicas differ); the record keeps it only to know when a member glob may expand differently and the closure must be derived again. */
const listingDigest=(path:string):string|null=>{try{return sha(JSON.stringify(readdirSync(path).sort()));}catch(error){const code=(error as NodeJS.ErrnoException).code;return code==="ENOENT"||code==="ENOTDIR"?sha("[]"):null;}};
const isListing=(path:string)=>path.startsWith(closure.listing);
const recordFile=(directory:string,root:string,workspace:string)=>join(directory,sha(JSON.stringify([resolve(root),workspace]))+".json");

function persist(directory:string,file:string,record:RecordV1):void{
 const temporary=file+"."+process.pid+".tmp";
 try{mkdirSync(directory,{recursive:true});writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);}catch{try{rmSync(temporary,{force:true});}catch{}}
}

/** 📼️ The record of the last answer for `workspace` in `directory`, trusted per file by its stat signature (modification and change time in ns, size, inode), per listing by its entry names (not an entry of the answer) and an absent file by staying absent; a file whose stat changed but whose content did not only refreshes its signature. Answers the manifests (files) only. `undefined` when there is no record or one manifest has other content (the closure must be derived again). Light: reads and stats only, no manifest parsing. */
export function remoteClosureRecalledV1(root:string,workspace:string,directory:string):readonly RemoteClosureEntryV1[]|undefined{
 const base=resolve(root),file=recordFile(directory,base,workspace);
 let previous:RecordV1|undefined;try{previous=JSON.parse(readFileSync(file,"utf8")) as RecordV1;}catch{return undefined;}
 if(previous?.version!==1||previous.workspace!==workspace)return undefined;
 let changed=false;const entries:(RemoteClosureEntryV1&Readonly<{signature:string|null}>)[]=[];
 for(const row of previous.entries){
  if(row.path.startsWith(closure.listing)){if(listingDigest(join(base,row.path.slice(closure.listing.length)))!==row.digest)return undefined;entries.push(row);continue;}
  const at=join(base,row.path),signature=signatureOf(at);
  if(signature!==null&&signature===row.signature||signature===null&&row.digest===null){entries.push(row);continue;}
  if(hashFile(at)!==row.digest)return undefined;
  changed=true;entries.push({path:row.path,digest:row.digest,signature});
 }
 if(changed)persist(directory,file,{version:1,workspace,entries});
 return entries.filter(row=>!isListing(row.path)).map(({path,digest})=>({path,digest}));
}

/** 📼️ Records the entries a derivation that started at `startedMs` found; a file modified within `pins.closure.racySeconds` before that start (it may have changed between its read and its stat) is recorded without signature and read again next time. */
export function remoteClosureRememberV1(root:string,workspace:string,directory:string,fresh:readonly RemoteClosureEntryV1[],startedMs:number):void{
 const base=resolve(root),racy=(startedMs-closure.racySeconds*1000)*1e6;
 const entries=fresh.map(row=>{
  if(row.path.startsWith(closure.listing))return{...row,signature:null};
  const at=join(base,row.path);let young=true,signature:string|null=null;
  try{const stat=lstatSync(at,{bigint:true});young=Number(stat.mtimeNs)>=racy;signature=`${stat.mtimeNs}:${stat.ctimeNs}:${stat.size}:${stat.ino}`;}catch{young=false;}
  return{...row,signature:young?null:signature};
 });
 persist(directory,recordFile(directory,base,workspace),{version:1,workspace,entries});
}
