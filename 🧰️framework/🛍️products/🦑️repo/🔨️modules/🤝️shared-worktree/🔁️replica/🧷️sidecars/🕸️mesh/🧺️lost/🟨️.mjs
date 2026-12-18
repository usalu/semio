/** 🧺️ The two verbs of the gate that clear a worktree of its local-only files before a rebaseline is lifted: `listing` (the children of directories the caller names, one level at a time, so the caller applies the ignore rules of the replica itself and the gate carries none) and `sweep-lost` (moves named files under `.cache/f/lost/<stamp>/` with their path kept). Node built-ins only; every fact about the disk is a port, so a test plays the whole decision on a temporary directory. A path is never followed through a symbolic link, never leaves the worktree and never lies below a protected root (`.git`, `.cache`).
 * @see ../🧬️schema/🔣️.json `Policy.lost`
 * @see ../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts */
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {join} from "node:path";

const portsV1={lstat:path=>lstatSync(path),readdir:path=>readdirSync(path,{withFileTypes:true}),exists:path=>existsSync(path),mkdirs:path=>{mkdirSync(path,{recursive:true});},rename:(from,to)=>{renameSync(from,to);},copy:(from,to,link)=>{if(link)symlinkSync(readlinkSync(from),to);else copyFileSync(from,to);},remove:path=>{rmSync(path,{force:true});},read:path=>readFileSync(path),real:path=>realpathSync(path),tracked:worktree=>{const out=spawnSync("git",["-C",worktree,"ls-files","-z","--cached"],{maxBuffer:1<<30});return out.status===0?new Set(out.stdout.toString("utf8").split("\u0000").filter(Boolean).map(path=>path.normalize("NFC"))):null;}};
const kindOf=info=>info.isSymbolicLink()?"l":info.isDirectory()?"d":info.isFile()?"f":"o";

/** 🧭️ Why a worktree-relative path is refused (`empty`, `too-long`, `absolute`, `separator` for a backslash or NUL, `traversal` for a `.` or `..` part or an empty part, `protected` below a root of `policy.protected`, compared without case and in NFC), `null` when it is acceptable. The empty path is the worktree itself and is acceptable only for a directory (`root`). */
export function lostPathVerdictV1(path,policy,root=false){
 if(typeof path!=="string")return "empty";
 if(path==="")return root?null:"empty";
 if(path.length>policy.maximumPathCharacters)return "too-long";
 if(path.startsWith("/")||/^[A-Za-z]:/u.test(path))return "absolute";
 if(/[\\\u0000]/u.test(path))return "separator";
 const parts=path.split("/");
 if(parts.some(part=>part===""||part==="."||part===".."))return "traversal";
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
  const refusal=lostPathVerdictV1(dir,policy,true)??lostWalkV1(worktree,dir===""?[]:dir.split("/"),ports);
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

/** 🧺️ Moves the named files under `<worktree>/.cache/f/lost/<stamp>/<path>`: a path the live source of this worktree tracks (`ports.tracked`, the files of the local git index, read-only; `null` when there is none) is `live` and never moves, whatever the caller listed, so a stale or incomplete list cannot take source out of the tree. At most `maximumPaths` rows `{path,bytes?,mtimeMs?}`; a path the verdict refuses, one below a link or a directory itself is `refused`, one that is gone `missing`, one whose size or modification time differs from the row (the replica wrote it meanwhile) `changed`, one whose target exists `exists`, one the move failed on `failed`; `live` counts the tracked ones. Only files and links move (a link is moved itself, never its target). Answers the counts, the bytes moved and at most `samples` paths of each refusal kind. */
export function lostSweepV1(worktree,stamp,rows,policy,given={}){
 const ports={...portsV1,...given};
 const report={version:1,stamp,directory:[...policy.directory.split("/"),stamp].join("/"),moved:0,bytes:0,missing:0,changed:0,exists:0,live:0,refused:0,failed:0,samples:{refused:[],failed:[]}};
 if(!new RegExp(policy.stampPattern,"u").test(stamp))throw Error(`stamp refused / Zeitstempel abgelehnt: ${String(stamp).slice(0,60)}`);
 if(rows.length>policy.maximumPaths)throw Error(`more than ${policy.maximumPaths} paths / mehr als ${policy.maximumPaths} Pfade`);
 const tracked=rows.length===0?null:ports.tracked(worktree);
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
  const target=join(worktree,...policy.directory.split("/"),stamp,...parts);
  if(ports.exists(target)){report.exists++;continue;}
  try{
   ports.mkdirs(join(target,".."));
   try{ports.rename(source,target);}catch(error){if(error?.code!=="EXDEV")throw error;ports.copy(source,target,info.isSymbolicLink());ports.remove(source);}
   report.moved++;report.bytes+=info.isSymbolicLink()?0:info.size;
  }catch(error){note("failed",path,String(error?.code??error?.message??"error"));}
 }
 return report;
}

/** 📖️ Reads the files `paths` (worktree-relative) whole and read-only: at most `maximumReadPaths` per call and `maximumReadTotalBytes` in all (the paths beyond a bound are in `rest`, to ask again), none above `maximumReadFileBytes`. A row is `{path,bytes,mtimeMs,sha256,base64}` or `{path,error}` with the refusal of `lostPathVerdictV1`, `ignored` (a part named in `policy.readIgnored`, compared without case and in NFC), `link` (a link on the way or the file itself), `escape` (its real path leaves the worktree), `missing`, `not-file`, `too-large` or `error`. Nothing is written and no link is followed.
 * @see ../🧬️schema/🔣️.json `Policy.lost` */
export function lostReadV1(worktree,paths,policy,ports=portsV1){
 const rows=[],rest=[],ignored=policy.readIgnored.map(name=>name.normalize("NFC").toLowerCase());let total=0,full=false,base;
 try{base=ports.real(worktree);}catch{base=null;}
 for(const [index,path] of paths.entries()){
  if(full||index>=policy.maximumReadPaths){rest.push(path);continue;}
  const refusal=lostPathVerdictV1(path,policy);
  if(refusal!==null){rows.push({path:String(path).slice(0,240),error:refusal});continue;}
  const parts=path.split("/");
  if(parts.some(part=>ignored.includes(part.normalize("NFC").toLowerCase()))){rows.push({path,error:"ignored"});continue;}
  const walked=lostWalkV1(worktree,parts.slice(0,-1),ports);
  if(walked!==null){rows.push({path,error:walked});continue;}
  const source=join(worktree,...parts);let info;
  try{info=ports.lstat(source);}catch(error){rows.push({path,error:error?.code==="ENOENT"||error?.code==="ENOTDIR"?"missing":"error"});continue;}
  if(info.isSymbolicLink()){rows.push({path,error:"link"});continue;}
  if(!info.isFile()){rows.push({path,error:"not-file"});continue;}
  if(info.size>policy.maximumReadFileBytes){rows.push({path,error:"too-large"});continue;}
  if(total+info.size>policy.maximumReadTotalBytes){full=true;rest.push(path);continue;}
  try{
   const real=ports.real(source);
   if(base===null||real!==join(base,...parts)){rows.push({path,error:"escape"});continue;}
   const data=ports.read(source);
   total+=data.length;
   rows.push({path,bytes:data.length,mtimeMs:info.mtimeMs,sha256:createHash("sha256").update(data).digest("hex"),base64:data.toString("base64")});
  }catch{rows.push({path,error:"error"});}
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
