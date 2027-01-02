/** 🧺️ The two verbs of the gate that clear a worktree of its local-only files before a rebaseline is lifted: `listing` (the children of directories the caller names, one level at a time, so the caller applies the ignore rules of the replica itself and the gate carries none) and `sweep-lost` (moves named files under `.cache/f/lost/<stamp>/` with their path kept). Node built-ins only; every fact about the disk is a port, so a test plays the whole decision on a temporary directory. A path is never followed through a symbolic link, never leaves the worktree and never lies below a protected root (`.git`, `.cache`).
 * @see ../🧬️schema/🔣️.json `Policy.lost`
 * @see ../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts */
import {createHash} from "node:crypto";
import {closeSync,constants,copyFileSync,existsSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";

const portsV1={lstat:path=>lstatSync(path),readdir:path=>readdirSync(path,{withFileTypes:true}),exists:path=>existsSync(path),mkdirs:path=>{mkdirSync(path,{recursive:true});},rename:(from,to)=>{renameSync(from,to);},copy:(from,to,link)=>{if(link)symlinkSync(readlinkSync(from),to);else copyFileSync(from,to);},remove:path=>{rmSync(path,{force:true});},write:(path,text)=>{writeFileSync(path,text);},digest:path=>{const hash=createHash("sha256"),buffer=Buffer.alloc(1<<20),fd=openSync(path,"r");try{for(let n=readSync(fd,buffer,0,buffer.length,null);n>0;n=readSync(fd,buffer,0,buffer.length,null))hash.update(buffer.subarray(0,n));}finally{closeSync(fd);}return hash.digest("hex");},read:path=>readFileSync(path),real:path=>realpathSync(path),open:path=>openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)),fstat:fd=>fstatSync(fd),readAt:(fd,buffer,position)=>readSync(fd,buffer,0,buffer.length,position),close:fd=>{closeSync(fd);},cancelled:()=>false,git:args=>spawnSync("git",args,{maxBuffer:1<<30}),tracked:(worktree,git)=>{const list=args=>{const out=git(["-c","core.fsmonitor=false","-C",worktree,...args]);return out.status===0?out.stdout.toString("utf8").split("\u0000").filter(Boolean).map(path=>path.normalize("NFC")):null;},index=list(["ls-files","-z","--cached"]);return index===null?null:new Set([...index,...(list(["ls-tree","-r","-z","--name-only","--full-tree","HEAD"])??[])]);}};
const kindOf=info=>info.isSymbolicLink()?"l":info.isDirectory()?"d":info.isFile()?"f":"o";

/** 🔓️ The root of `policy.readable` a worktree-relative path equals or lies below, compared exactly, else `null`: the folders below a protected root that `listing` and `read` may look into, named one by one. No verb that moves or writes asks this. */
export const lostReadableV1=(path,policy)=>(policy.readable??[]).find(root=>path===root||path.startsWith(`${root}/`))??null;

/** 🧭️ Why a worktree-relative path is refused (`empty`, `too-long`, `absolute`, `separator` for a backslash or NUL, `traversal` for a `.` or `..` part or an empty part, `protected` below a root of `policy.protected`, compared without case and in NFC), `null` when it is acceptable. The empty path is the worktree itself and is acceptable only for a directory (`root`). With `reading` a path `lostReadableV1` names is acceptable. */
export function lostPathVerdictV1(path,policy,root=false,reading=false){
 if(typeof path!=="string")return "empty";
 if(path==="")return root?null:"empty";
 if(path.length>policy.maximumPathCharacters)return "too-long";
 if(path.startsWith("/")||/^[A-Za-z]:/u.test(path))return "absolute";
 if(/[\\\u0000]/u.test(path))return "separator";
 const parts=path.split("/");
 if(parts.some(part=>part===""||part==="."||part===".."))return "traversal";
 if(reading&&lostReadableV1(path,policy)!==null)return null;
 const first=parts[0].normalize("NFC").toLowerCase();
 return policy.protected.some(name=>name.normalize("NFC").toLowerCase()===first)?"protected":null;
}

/** 🔗️ Walks the parts of a directory path below `worktree` with `lstat` and answers why it cannot be used (`missing`, `link` for a symbolic link anywhere on the way, `not-directory`), `null` when every part is a plain directory. */
export function lostWalkV1(worktree,parts,ports=portsV1){
 let at=worktree;
 for(const part of parts){
  at=join(at,part);let info;
  try{info=ports.lstat(at);}catch(error){return error?.code==="ENOENT"||error?.code==="ENOTDIR"?"missing":"error";}
  if(info.isSymbolicLink())return "link";
  if(!info.isDirectory())return "not-directory";
 }
 return null;
}

/** 📂️ The children of the directories `dirs` (worktree-relative, `""` is the root), at most `maximumDirectories` and, once `maximumListedEntries` children were listed, no further directory (`rest`: the directories not listed, to ask again; a directory is always listed whole up to `maximumDirectoryEntries`, `truncated` names one cut there). A row is `{dir,entries:[[name,kind,bytes,mtimeMs]]}` with the kind `d` directory, `f` file, `l` link, `o` other, or `{dir,error}` with the refusal or `missing`, `link`, `not-directory`, `error`. Sorted by name; nothing is followed. */
export function lostListV1(worktree,dirs,policy,ports=portsV1){
 const rows=[],rest=[],truncated=[];let entries=0;
 for(const [index,dir] of dirs.entries()){
  if(index>=policy.maximumDirectories||entries>=policy.maximumListedEntries){rest.push(dir);continue;}
  const refusal=lostPathVerdictV1(dir,policy,true,true)??lostWalkV1(worktree,dir===""?[]:dir.split("/"),ports);
  if(refusal!==null){rows.push({dir,error:refusal});continue;}
  let items;try{items=ports.readdir(dir===""?worktree:join(worktree,...dir.split("/")));}catch{rows.push({dir,error:"error"});continue;}
  items.sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
  const cut=items.length>policy.maximumDirectoryEntries,out=[];
  for(const item of cut?items.slice(0,policy.maximumDirectoryEntries):items){
   try{const info=ports.lstat(join(worktree,...(dir===""?[]:dir.split("/")),item.name));out.push([item.name,kindOf(info),info.size,info.mtimeMs]);}catch{}
  }
  if(cut)truncated.push(dir);
  entries+=out.length;rows.push({dir,entries:out});
 }
 return {version:1,rows,rest,entries,truncated};
}

/** 🗃️ Where the sweep `stamp` keeps `path` below `policy.directory`: the bounded layout of the replica (`<ms>-<digest>/<name>`, `ms` the 13 digits that lead the stamp or zeros, `digest` the first `layout.digestCharacters` hex characters of SHA-256 of `<stamp>\n<path>`, `name` the file name cut to its last `layout.maximumNameCharacters` characters), so the depth of the path never reaches the location; the folder's manifest names the path.
 * @see ../../../🗃️lost-layout/🧬️schema/🔣️.json
 * @see ../🧬️schema/🔣️.json `Policy.lost.layout` */
export function lostPlaceV1(stamp,path,layout){
 const first=stamp.split("-")[0],ms=/^[0-9]{13}$/u.test(first)?first:layout.zeroMilliseconds,digest=createHash("sha256").update(`${stamp}\n${path}`).digest("hex").slice(0,layout.digestCharacters);
 const base=path.split("/").at(-1),name=Array.from(base===layout.manifestName?`${layout.reservedPrefix}${base}`:base).slice(-layout.maximumNameCharacters).join("");
 return {folder:`${ms}-${digest}`,name};
}

/** 🧺️ Moves the named files under `<worktree>/.cache/f/lost/<ms>-<digest>/<name>` (`lostPlaceV1`, with a `.lost.json` that names the path, the stamp and the digest of the bytes): a path the live source of this worktree tracks (`ports.tracked`, the files of the local git index and of HEAD, read-only, so a damaged index never exposes committed source; `null` when git cannot answer, which refuses the whole sweep) is `live` and never moves, whatever the caller listed, so a stale or incomplete list cannot take source out of the tree. At most `maximumPaths` rows `{path,bytes?,mtimeMs?}`; a path the verdict refuses, one below a link or a directory itself is `refused`, one that is gone `missing`, one whose size or modification time differs from the row (the replica wrote it meanwhile) `changed`, one whose target exists `exists`, one the move failed on `failed`; `live` counts the tracked ones. Only files and links move (a link is moved itself, never its target). Answers the counts, the bytes moved and at most `samples` paths of each refusal kind. */
export function lostSweepV1(worktree,stamp,rows,policy,given={}){
 const ports={...portsV1,...given};
 const report={version:1,stamp,directory:policy.directory,moved:0,bytes:0,missing:0,changed:0,exists:0,live:0,refused:0,failed:0,samples:{refused:[],failed:[]}};
 if(!new RegExp(policy.stampPattern,"u").test(stamp))throw Error(`stamp refused / Zeitstempel abgelehnt: ${String(stamp).slice(0,60)}`);
 if(rows.length>policy.maximumPaths)throw Error(`more than ${policy.maximumPaths} paths / mehr als ${policy.maximumPaths} Pfade`);
 const tracked=rows.length===0?null:ports.tracked(worktree,ports.git);
 if(rows.length>0&&tracked===null)throw Error("live source unknown: the git index and HEAD could not be read / Lebende Quelle unbekannt: Git-Index und HEAD nicht lesbar");
 const note=(kind,path,why)=>{report[kind]++;if(report.samples[kind==="failed"?"failed":"refused"].length<policy.samples)report.samples[kind==="failed"?"failed":"refused"].push({path:String(path).slice(0,240),reason:why});};
 for(const row of rows){
  const path=row?.path,refusal=lostPathVerdictV1(path,policy);
  if(refusal!==null){note("refused",path,refusal);continue;}
  if(tracked?.has(path.normalize("NFC"))){report.live++;continue;}
  const parts=path.split("/"),walked=lostWalkV1(worktree,parts.slice(0,-1),ports);
  if(walked==="missing"){report.missing++;continue;}
  if(walked!==null){note("refused",path,walked);continue;}
  const source=join(worktree,...parts);let info;
  try{info=ports.lstat(source);}catch(error){if(error?.code==="ENOENT"||error?.code==="ENOTDIR")report.missing++;else note("failed",path,String(error?.code??"error"));continue;}
  if(!info.isFile()&&!info.isSymbolicLink()){note("refused",path,"not-file");continue;}
  if(typeof row.bytes==="number"&&row.bytes!==info.size||typeof row.mtimeMs==="number"&&row.mtimeMs!==info.mtimeMs){report.changed++;continue;}
  const place=lostPlaceV1(stamp,path,policy.layout),folder=join(worktree,...policy.directory.split("/"),place.folder),target=join(folder,place.name);
  if(ports.exists(target)){report.exists++;continue;}
  try{
   ports.mkdirs(folder);
   try{ports.rename(source,target);}catch(error){if(error?.code!=="EXDEV")throw error;ports.copy(source,target,info.isSymbolicLink());ports.remove(source);}
   ports.write(join(folder,policy.layout.manifestName),`${JSON.stringify({version:1,path,hlc:stamp,origin:policy.layout.origin,name:place.name,bytes:info.isSymbolicLink()?0:info.size,sha256:info.isSymbolicLink()?"":ports.digest(target)})}\n`);
   report.moved++;report.bytes+=info.isSymbolicLink()?0:info.size;
  }catch(error){note("failed",path,String(error?.code??error?.message??"error"));}
 }
 return report;
}

const lostSameFileV1=(a,b)=>a.size===b.size&&a.mtimeMs===b.mtimeMs&&a.ino===b.ino&&a.dev===b.dev;

/** 🧩️ The bytes `offset` to `offset+length` of one file and the sha256 of the whole file, from one streamed pass in chunks: the file is stat-ed before and after (the open file and the path), so bytes and digest belong to one version; `changed` when size, modification time or identity moved, `cancelled` when `ports.cancelled` said so between two chunks. `buffer` is the one chunk the call streams through; `length` 0 asks for the digest alone. */
function lostPartV1(source,offset,length,listed,ports,buffer){
 let fd;
 try{fd=ports.open(source);}catch{return {error:"error"};}
 try{
  const before=ports.fstat(fd);
  if(!lostSameFileV1(listed,before))return {error:"changed"};
  const hash=createHash("sha256"),data=Buffer.alloc(length);let at=0;
  while(at<=before.size){
   if(ports.cancelled())return {error:"cancelled"};
   const count=ports.readAt(fd,buffer,at);
   if(count===0)break;
   hash.update(buffer.subarray(0,count));
   const from=Math.max(at,offset),to=Math.min(at+count,offset+length);
   if(to>from)buffer.copy(data,from-offset,from-at,to-at);
   at+=count;
  }
  let after,named;
  try{after=ports.fstat(fd);named=ports.lstat(source);}catch{return {error:"changed"};}
  return at===before.size&&lostSameFileV1(before,after)&&lostSameFileV1(before,named)?{data,sha256:hash.digest("hex")}:{error:"changed"};
 }catch{return {error:"error"};}finally{ports.close(fd);}
}

/** 📖️ Reads files (worktree-relative) read-only: at most `maximumReadPaths` entries per call. An entry that is a path asks for the whole file: none above `maximumReadFileBytes`, at most `maximumReadTotalBytes` in all; its row is `{path,bytes,mtimeMs,sha256,base64}`. An entry `{path,offset,length}` asks for one part of a file of at most `maximumPartFileBytes`; an answer to a call with a part carries at most `maximumReadFileBytes` in all, `length` is cut to that bound and to the end of the file; its row is `{path,offset,length,bytes,mtimeMs,sha256,base64}` with `bytes` the size and `sha256` the digest of the whole file and `end` when the part reaches the end. The entries beyond a bound are in `rest`, to ask again. A refused entry answers `{path,error}` with the refusal of `lostPathVerdictV1`, `ignored` (a part named in `policy.readIgnored`, compared without case and in NFC), `link` (a link on the way or the file itself), `escape` (its real path leaves the worktree), `missing`, `not-file`, `too-large` or `error`, and for a part `range` (`offset` or `length` no whole number, negative, or `length` 0), `offset` (beyond the end), `changed` (written while read) or `cancelled`. With `digests` no content is answered: a row is `{path,bytes,mtimeMs,sha256}` of the whole file, only for files a part could read (at most `maximumPartFileBytes`, a part entry is refused as `part`), at most `maximumDigestPaths` entries and `maximumDigestTotalBytes` hashed per call, one file above that budget alone, one file after another in small chunks, and the answer says `digests:true`. Nothing is written and no link is followed.
 * @see ../🧬️schema/🔣️.json `Policy.lost` `ReadEntry` */
export function lostReadV1(worktree,paths,policy,given={},digests=false){
 const ports={...portsV1,...given},rows=[],rest=[],ignored=policy.readIgnored.map(name=>name.normalize("NFC").toLowerCase()),partial=entry=>entry!==null&&typeof entry==="object",limit=digests?policy.maximumDigestTotalBytes:paths.some(partial)?policy.maximumReadFileBytes:policy.maximumReadTotalBytes,most=digests?policy.maximumDigestPaths:policy.maximumReadPaths,buffer=Buffer.alloc(digests?1<<16:1<<20);let total=0,full=false,base;
 try{base=ports.real(worktree);}catch{base=null;}
 for(const [index,entry] of paths.entries()){
  if(full||index>=most){rest.push(entry);continue;}
  const part=partial(entry),path=part?entry.path:entry,refusal=lostPathVerdictV1(path,policy,false,true);
  if(refusal!==null){rows.push({path:String(path).slice(0,240),error:refusal});continue;}
  const parts=path.split("/");
  if(parts.slice(lostReadableV1(path,policy)?.split("/").length??0).some(name=>ignored.includes(name.normalize("NFC").toLowerCase()))){rows.push({path,error:"ignored"});continue;}
  const walked=lostWalkV1(worktree,parts.slice(0,-1),ports);
  if(walked!==null){rows.push({path,error:walked});continue;}
  const source=join(worktree,...parts);let info;
  try{info=ports.lstat(source);}catch(error){rows.push({path,error:error?.code==="ENOENT"||error?.code==="ENOTDIR"?"missing":"error"});continue;}
  if(info.isSymbolicLink()){rows.push({path,error:"link"});continue;}
  if(!info.isFile()){rows.push({path,error:"not-file"});continue;}
  if(info.size>(part||digests?policy.maximumPartFileBytes:policy.maximumReadFileBytes)){rows.push({path,error:"too-large"});continue;}
  if(digests&&part){rows.push({path,error:"part"});continue;}
  if(part&&!(Number.isSafeInteger(entry.offset)&&entry.offset>=0&&Number.isSafeInteger(entry.length)&&entry.length>0)){rows.push({path,error:"range"});continue;}
  if(part&&entry.offset>info.size){rows.push({path,error:"offset"});continue;}
  const length=part?Math.min(entry.length,policy.maximumReadFileBytes,info.size-entry.offset):info.size;
  if(total+length>limit&&!(digests&&total===0)){full=true;rest.push(entry);continue;}
  try{
   const real=ports.real(source);
   if(base===null||real!==join(base,...parts)){rows.push({path,error:"escape"});continue;}
   if(digests){
    total+=length;
    const read=lostPartV1(source,0,0,info,ports,buffer);
    rows.push(read.error===undefined?{path,bytes:info.size,mtimeMs:info.mtimeMs,sha256:read.sha256}:{path,error:read.error});
    continue;
   }
   if(part){
    const read=lostPartV1(source,entry.offset,length,info,ports,buffer);
    if(read.error!==undefined){rows.push({path,error:read.error});continue;}
    total+=length;
    rows.push({path,offset:entry.offset,length,bytes:info.size,mtimeMs:info.mtimeMs,sha256:read.sha256,base64:read.data.toString("base64"),...entry.offset+length===info.size?{end:true}:{}});
    continue;
   }
   const data=ports.read(source);
   total+=data.length;
   rows.push({path,bytes:data.length,mtimeMs:info.mtimeMs,sha256:createHash("sha256").update(data).digest("hex"),base64:data.toString("base64")});
  }catch{rows.push({path,error:"error"});}
 }
 return {version:1,...digests?{digests:true}:{},rows,rest,bytes:total};
}

/** 🗂️ Why a round folder of the lost directory is unusable (`not-directory` for a link or a file in its place, `manifest-missing`, `manifest-invalid` for a manifest that is a link, too large, not JSON or not the closed record of `🗃️lost-layout` with a plain file name, `not-file` for kept bytes that are missing, a link or not a file), `null` when the round is whole. Reads the manifest and looks at the kept file, nothing else; nothing is followed through a link.
 * @see ../../../🗃️lost-layout/🧬️schema/🔣️.json `Manifest` */
export function lostRoundCheckV1(base,name,policy,ports=portsV1){
 const folder=join(base,name);let info;
 try{info=ports.lstat(folder);}catch{return {error:"not-directory"};}
 if(!info.isDirectory())return {error:"not-directory"};
 const common={writtenMs:info.mtimeMs},manifestFile=join(folder,policy.layout.manifestName);let stat;
 try{stat=ports.lstat(manifestFile);}catch{return {...common,error:"manifest-missing"};}
 if(!stat.isFile()||stat.size>policy.rounds.maximumManifestBytes)return {...common,error:"manifest-invalid"};
 let record;try{record=JSON.parse(ports.read(manifestFile).toString("utf8"));}catch{return {...common,error:"manifest-invalid"};}
 const plain=value=>typeof value==="string"&&value!==""&&value!=="."&&value!==".."&&value!==policy.layout.manifestName&&!/[\\/\u0000]/u.test(value);
 if(record===null||typeof record!=="object"||Array.isArray(record)||record.version!==1||typeof record.path!=="string"||record.path===""||typeof record.hlc!=="string"||typeof record.origin!=="string"||!plain(record.name)||!Number.isSafeInteger(record.bytes)||record.bytes<0||typeof record.sha256!=="string"||!/^(?:[0-9a-f]{64})?$/u.test(record.sha256))return {...common,error:"manifest-invalid"};
 let kept;try{kept=ports.lstat(join(folder,record.name));}catch{return {...common,record,error:"not-file"};}
 if(!kept.isFile())return {...common,record,error:"not-file"};
 return {...common,record,bytes:kept.size};
}

const lostRoundNameV1=(name,policy)=>typeof name==="string"&&new RegExp(policy.rounds.folderPattern,"u").test(name);

/** 🗃️ The rounds below the lost directory of the replica, read-only (`lost` verb, request `{sinceMs,after,limit}`): `{round,eventMs,writtenMs,path,reason,origin,name,bytes,sha256}` per round in the order of the round name, only those written at or after `sinceMs` and after the round name `after`, at most `limit` (bounded by `rounds.maximumPage`), `next` is the cursor for the following page or `null`. A round that is not whole carries `error` of `lostRoundCheckV1` instead of the record. `reason` is `sweep` for the rounds of the gate and `set-aside` for those the replica kept. The lost directory and every part of its path must be plain directories, a folder whose name is not a round name is not listed, and nothing outside it is read.
 * @see ../🧬️schema/🔣️.json `Policy.lost.rounds` */
export function lostRoundsV1(worktree,request,policy,ports=portsV1){
 const parts=policy.directory.split("/"),walked=lostWalkV1(worktree,parts,ports);
 if(walked!==null)return {version:1,rows:[],next:null,error:walked};
 const base=join(worktree,...parts),limit=Math.min(Number.isSafeInteger(request.limit)&&request.limit>0?request.limit:policy.rounds.defaultPage,policy.rounds.maximumPage),since=Number.isFinite(request.sinceMs)?request.sinceMs:0,after=typeof request.after==="string"?request.after:"";
 let items;try{items=ports.readdir(base);}catch{return {version:1,rows:[],next:null,error:"error"};}
 const names=items.map(item=>item.name).filter(name=>lostRoundNameV1(name,policy)&&name>after).sort(),rows=[];let next=null;
 for(const name of names){
  const check=lostRoundCheckV1(base,name,policy,ports);
  if(check.writtenMs!==undefined&&check.writtenMs<since)continue;
  if(rows.length>=limit){next=rows.at(-1).round;break;}
  const head={round:name,eventMs:Number(name.slice(0,13)),writtenMs:check.writtenMs??null};
  rows.push(check.record===undefined||check.error==="not-file"?{...head,error:check.error,...check.record===undefined?{}:{path:check.record.path}}:{...head,path:check.record.path,reason:check.record.origin===policy.layout.origin?"sweep":"set-aside",origin:check.record.origin,name:check.record.name,bytes:check.bytes,sha256:check.record.sha256});
 }
 return {version:1,rows,next};
}

/** 📖️ Reads the bytes of the named rounds below the lost directory whole and read-only (`lost` verb, request `{rounds}`): at most `maximumReadPaths` rounds per call, none above `maximumReadFileBytes`, at most `maximumReadTotalBytes` in all (the rounds beyond a bound are in `rest`). A row is `{round,path,name,bytes,mtimeMs,sha256,verified,base64}` (`verified` says the bytes hash to the digest of the manifest) or `{round,error}` with `name` for a name that is not a round name, the error of `lostRoundCheckV1`, `missing`, `link`, `too-large`, `escape` or `error`. Only the folder and the file the manifest names are opened, no link is followed and nothing is written.
 * @see ../🧬️schema/🔣️.json `Policy.lost.rounds` */
export function lostRoundReadV1(worktree,names,policy,ports=portsV1){
 const parts=policy.directory.split("/"),rows=[],rest=[],walked=lostWalkV1(worktree,parts,ports);let total=0,full=false,real=null;
 if(walked!==null)return {version:1,rows:names.map(round=>({round:String(round).slice(0,80),error:walked})),rest:[],bytes:0};
 const base=join(worktree,...parts);
 try{real=ports.real(base);}catch{}
 for(const [index,round] of names.entries()){
  if(full||index>=policy.maximumReadPaths){rest.push(round);continue;}
  if(!lostRoundNameV1(round,policy)){rows.push({round:String(round).slice(0,80),error:"name"});continue;}
  const check=lostRoundCheckV1(base,round,policy,ports);
  if(check.record===undefined||check.error!==undefined){rows.push({round,error:check.error});continue;}
  const file=join(base,round,check.record.name);
  if(check.bytes>policy.maximumReadFileBytes){rows.push({round,error:"too-large"});continue;}
  if(total+check.bytes>policy.maximumReadTotalBytes){full=true;rest.push(round);continue;}
  try{
   if(real===null||ports.real(file)!==join(real,round,check.record.name)){rows.push({round,error:"escape"});continue;}
   const data=ports.read(file),sha256=createHash("sha256").update(data).digest("hex");
   total+=data.length;
   rows.push({round,path:check.record.path,name:check.record.name,bytes:data.length,mtimeMs:check.writtenMs,sha256,verified:check.record.sha256===sha256,base64:data.toString("base64")});
  }catch{rows.push({round,error:"error"});}
 }
 return {version:1,rows,rest,bytes:total};
}

/** 🏷️ Whether `name` is a name of the lost directory that is not a round (`rounds.folderPattern`) and safe to name in a request: a single path part of at most `legacy.maximumNameCharacters` characters, neither `.` nor `..`, without a separator, a backslash or a control character, and not the manifest name. These are the older folders and files the replica kept before the round layout (`<hlc>` folders that hold the original path, `index-…` copies, `stale-writes.jsonl`).
 * @see ../🧬️schema/🔣️.json `Policy.lost.legacy` */
export const lostLegacyNameV1=(name,policy)=>typeof name==="string"&&name!==""&&Array.from(name).length<=policy.legacy.maximumNameCharacters&&name!=="."&&name!==".."&&name!==policy.layout.manifestName&&!/[\\/\u0000-\u001f\u007f]/u.test(name)&&!new RegExp(policy.rounds.folderPattern,"u").test(name);

const lostLegacyPartV1=part=>typeof part==="string"&&part!==""&&part!=="."&&part!==".."&&!/[\\/\u0000-\u001f\u007f]/u.test(part);

/** 🗂️ The children of the lost directory that are not rounds, read-only (`{op:"entries",sinceMs,after,limit}`): `{entry,kind,writtenMs,bytes}` per child in name order (`kind` `d`, `f`, `l` or `o`, `bytes` only of a file), written at or after `sinceMs`, after the name `after`, at most `limit` (bounded by `legacy.maximumPage`), `next` the cursor of the next page or `null`. The same walk as `lostRoundsV1`: every part of the directory must be a plain directory, nothing is followed and nothing is read but names and `lstat`.
 * @see ../🧬️schema/🔣️.json `Policy.lost.legacy` */
export function lostEntriesV1(worktree,request,policy,ports=portsV1){
 const parts=policy.directory.split("/"),walked=lostWalkV1(worktree,parts,ports);
 if(walked!==null)return {version:1,rows:[],next:null,error:walked};
 const base=join(worktree,...parts),limit=Math.min(Number.isSafeInteger(request.limit)&&request.limit>0?request.limit:policy.legacy.defaultPage,policy.legacy.maximumPage),since=Number.isFinite(request.sinceMs)?request.sinceMs:0,after=typeof request.after==="string"?request.after:"";
 let items;try{items=ports.readdir(base);}catch{return {version:1,rows:[],next:null,error:"error"};}
 const names=items.map(item=>item.name).filter(name=>lostLegacyNameV1(name,policy)&&name>after).sort(),rows=[];let next=null;
 for(const name of names){
  let info;try{info=ports.lstat(join(base,name));}catch{continue;}
  if(info.mtimeMs<since)continue;
  if(rows.length>=limit){next=rows.at(-1).entry;break;}
  rows.push({entry:name,kind:kindOf(info),writtenMs:info.mtimeMs,bytes:info.isFile()?info.size:null});
 }
 return {version:1,rows,next};
}

/** 🌳️ The files below one non-round child of the lost directory (`{op:"tree",entry}`): `{path,kind,bytes,mtimeMs}` per file (`f`) or link (`l`, listed, never entered) with the path below the entry, in name order, at most `legacy.maximumTreeFiles` rows and `legacy.maximumTreeDepth` levels (`truncated` says a bound was hit). A child that is a file is its own single row with the path `""`. The entry must be a plain directory or file, never a link.
 * @see ../🧬️schema/🔣️.json `Policy.lost.legacy` */
export function lostTreeV1(worktree,entry,policy,ports=portsV1){
 const parts=policy.directory.split("/"),walked=lostWalkV1(worktree,parts,ports);
 if(walked!==null)return {version:1,entry:String(entry).slice(0,200),rows:[],truncated:false,error:walked};
 if(!lostLegacyNameV1(entry,policy))return {version:1,entry:String(entry).slice(0,200),rows:[],truncated:false,error:"name"};
 const base=join(worktree,...parts,entry);let info;
 try{info=ports.lstat(base);}catch{return {version:1,entry,rows:[],truncated:false,error:"missing"};}
 if(info.isSymbolicLink())return {version:1,entry,rows:[],truncated:false,error:"link"};
 if(info.isFile())return {version:1,entry,rows:[{path:"",kind:"f",bytes:info.size,mtimeMs:info.mtimeMs}],truncated:false};
 if(!info.isDirectory())return {version:1,entry,rows:[],truncated:false,error:"not-directory"};
 const rows=[];let truncated=false;
 const walk=(directory,prefix,depth)=>{
  let items;try{items=ports.readdir(directory);}catch{return;}
  items.sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
  for(const item of items){
   if(truncated)return;
   if(!lostLegacyPartV1(item.name))continue;
   let child;try{child=ports.lstat(join(directory,item.name));}catch{continue;}
   const path=prefix===""?item.name:`${prefix}/${item.name}`;
   if(child.isDirectory()){if(depth+1>=policy.legacy.maximumTreeDepth){truncated=true;return;}walk(join(directory,item.name),path,depth+1);continue;}
   if(rows.length>=policy.legacy.maximumTreeFiles){truncated=true;return;}
   rows.push({path,kind:child.isSymbolicLink()?"l":child.isFile()?"f":"o",bytes:child.isFile()?child.size:null,mtimeMs:child.mtimeMs});
  }
 };
 walk(base,"",0);
 return {version:1,entry,rows,truncated};
}

/** 📖️ Reads named files of non-round children of the lost directory whole and read-only (`{op:"fetch",files:[{entry,path}]}`, `path` `""` for a child that is a file): at most `maximumReadPaths` files per call, none above `maximumReadFileBytes`, at most `maximumReadTotalBytes` in all (`rest` names the requests beyond a bound). A row is `{entry,path,bytes,mtimeMs,sha256,base64}` or `{entry,path,error}` with `name`, `path` (a part that is empty, `.`, `..` or has a separator), the refusal of the walk (`missing`, `link`, `not-directory`), `not-file`, `too-large`, `escape` or `error`. Every part of the way is looked at with `lstat`, no link is followed, the real path must stay below the lost directory, nothing is written.
 * @see ../🧬️schema/🔣️.json `Policy.lost.legacy` */
export function lostFilesReadV1(worktree,requests,policy,ports=portsV1){
 const parts=policy.directory.split("/"),rows=[],rest=[],walked=lostWalkV1(worktree,parts,ports);let total=0,full=false,real=null;
 const label=request=>({entry:String(request?.entry).slice(0,200),path:String(request?.path??"").slice(0,400)});
 if(walked!==null)return {version:1,rows:requests.map(request=>({...label(request),error:walked})),rest:[],bytes:0};
 const base=join(worktree,...parts);
 try{real=ports.real(base);}catch{}
 for(const [index,request] of requests.entries()){
  if(full||index>=policy.maximumReadPaths){rest.push(label(request));continue;}
  const entry=request?.entry,path=request?.path??"",segments=path===""?[]:typeof path==="string"?path.split("/"):null;
  if(!lostLegacyNameV1(entry,policy)){rows.push({...label(request),error:"name"});continue;}
  if(segments===null||!segments.every(lostLegacyPartV1)||Array.from(path).length>policy.maximumPathCharacters){rows.push({...label(request),error:"path"});continue;}
  const inner=lostWalkV1(base,[entry,...segments.slice(0,-1)],ports);
  if(inner!==null&&!(segments.length===0&&inner==="not-directory")){rows.push({...label(request),error:inner});continue;}
  const file=join(base,entry,...segments);let info;
  try{info=ports.lstat(file);}catch(error){rows.push({...label(request),error:error?.code==="ENOENT"||error?.code==="ENOTDIR"?"missing":"error"});continue;}
  if(info.isSymbolicLink()){rows.push({...label(request),error:"link"});continue;}
  if(!info.isFile()){rows.push({...label(request),error:"not-file"});continue;}
  if(info.size>policy.maximumReadFileBytes){rows.push({...label(request),error:"too-large"});continue;}
  if(total+info.size>policy.maximumReadTotalBytes){full=true;rest.push(label(request));continue;}
  try{
   if(real===null||ports.real(file)!==join(real,entry,...segments)){rows.push({...label(request),error:"escape"});continue;}
   const data=ports.read(file);total+=data.length;
   rows.push({entry,path,bytes:data.length,mtimeMs:info.mtimeMs,sha256:createHash("sha256").update(data).digest("hex"),base64:data.toString("base64")});
  }catch{rows.push({...label(request),error:"error"});}
 }
 return {version:1,rows,rest,bytes:total};
}

/** 📥️ Reads a stream whole as JSON, refusing more than `maximumBytes` (the caller closes its end; an empty stream is `{}`). */
export async function lostReadJsonV1(stream,maximumBytes){
 const chunks=[];let bytes=0;
 for await(const chunk of stream){bytes+=chunk.length;if(bytes>maximumBytes)throw Error(`input larger than ${maximumBytes} bytes / Eingabe größer als ${maximumBytes} Bytes`);chunks.push(chunk);}
 const text=Buffer.concat(chunks).toString("utf8").trim();
 return text===""?{}:JSON.parse(text);
}
