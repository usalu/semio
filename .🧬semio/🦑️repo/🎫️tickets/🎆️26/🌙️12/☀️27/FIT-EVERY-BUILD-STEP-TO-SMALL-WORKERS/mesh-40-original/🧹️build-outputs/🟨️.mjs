/** 🧹️ The build outputs of a worktree that the replica never shares and that a build makes again: `dist`, `cargo-artifacts-*`, `pkg` beside a `Cargo.toml`, `.lake/build` and oversized aged logs (`BuildOutputPolicy` of the mesh schema, `Policy.disk.buildOutputs`). Node built-ins and `git` only, so the same file runs in the gate of the mesh, in the sidecar and in the `build-outputs` class of `repo fleet collect`; every fact about the machine (which paths the replica ignores, which are tracked, which a process holds) is a port, so a test plays the whole decision without a repository.
 * @see ../🧬️schema/🔣️.json
 * @see ../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts
 * @see https://git-scm.com/docs/git-check-ignore */
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,readdirSync,readlinkSync,renameSync,rmSync} from "node:fs";
import {join} from "node:path";

const plain=name=>name.normalize("NFC").replaceAll("\uFE0F","");
const glob=pattern=>new RegExp(`^${pattern.split("*").map(part=>part.replace(/[.+?^${}()|[\]\\]/gu,"\\$&")).join("[^/]*")}$`,"u");
const blocks=info=>info.blocks===undefined?info.size:info.blocks*512;
const run=(program,args,options)=>spawnSync(program,args,{encoding:"utf8",maxBuffer:256*2**20,windowsHide:true,...options});

/** 🏷️ Tells whether a name is a ticket output folder (`🗑️generated` in either spelling): everything below is local to the machine whatever the root `.gitignore` says. */
export const buildOutputsLocalNameV1=(name,policy)=>policy.generatedNames.some(known=>plain(known)===plain(name));

/** 🔎️ Walks the worktree for candidates, depth first and bounded by `deadline`: a directory named like a declared output (`names`, `pkg` beside its manifest, `.lake/build`) is a candidate and is not entered; `pruned` directories and links are never entered; a file is a candidate when it is larger than `logBytes` and is called like a log (`logNames`) or lies below a ticket output folder. Answers `{rows:[{rel,path,kind,local}],partial}` sorted by `rel`; `rel` has `/` separators, `local` says the path lies below a ticket output folder. */
export function buildOutputsDiscoverV1(worktree,policy,options={}){
 const {deadline=Date.now()+policy.discoverMilliseconds,cancelled=()=>false}=options,names=policy.names.map(glob),logs=policy.logNames.map(glob),images=(policy.imageNames??[]).map(glob),pruned=new Set(policy.pruned),rows=[],stack=[{rel:"",local:false}];
 let partial=false;
 while(stack.length>0){
  if(cancelled()||Date.now()>=deadline){partial=true;break;}
  const {rel,local}=stack.pop();let items;try{items=readdirSync(rel===""?worktree:join(worktree,...rel.split("/")),{withFileTypes:true});}catch{continue;}
  const here=new Set(items.map(item=>item.name));
  for(const item of items){
   const name=item.name,next=rel===""?name:`${rel}/${name}`;
   if(item.isSymbolicLink())continue;
   if(item.isDirectory()){
    if(pruned.has(name))continue;
    const nested=policy.nested.find(path=>path[0]===name),beside=policy.besideManifest.find(row=>row.name===name&&here.has(row.manifest));
    if(nested!==undefined){const target=`${next}/${nested.slice(1).join("/")}`;try{if(lstatSync(join(worktree,...target.split("/"))).isDirectory())rows.push({rel:target,path:join(worktree,...target.split("/")),kind:"directory",local});}catch{}continue;}
    if(images.some(expression=>expression.test(name))){rows.push({rel:next,path:join(worktree,...next.split("/")),kind:"image",local});continue;}
    if(beside!==undefined||names.some(expression=>expression.test(name))){rows.push({rel:next,path:join(worktree,...next.split("/")),kind:"directory",local});continue;}
    stack.push({rel:next,local:local||buildOutputsLocalNameV1(name,policy)});
   }else if(item.isFile()&&(local||logs.some(expression=>expression.test(name))||images.some(expression=>expression.test(name)))){
    try{if(lstatSync(join(worktree,...next.split("/"))).size>policy.logBytes)rows.push({rel:next,path:join(worktree,...next.split("/")),kind:images.some(expression=>expression.test(name))?"image":"log",local});}catch{}
   }
  }
 }
 return {rows:rows.sort((left,right)=>left.rel<right.rel?-1:left.rel>right.rel?1:0),partial};
}

/** 🙈️ The paths among `rels` (worktree-relative, `/` separators) that the root `.gitignore` of the worktree ignores and no other source (a nested `.gitignore`, `.git/info/exclude`, the global excludes) decides: `git check-ignore -v` names the pattern that decides, and only a pattern of the root `.gitignore` that is no negation counts, because the replica reads the root file alone and a path a nested file ignores is still shared. `null` when git does not answer. */
export function buildOutputsGitIgnoredV1(worktree,rels,spawn=run){
 if(rels.length===0)return new Set();
 const done=spawn("git",["-c","core.fsmonitor=false","-C",worktree,"-c","core.quotepath=false","check-ignore","--no-index","-v","-z","--stdin"],{input:rels.join("\0"),timeout:60_000,env:{...process.env,GIT_OPTIONAL_LOCKS:"0"}});
 if(done.error!==undefined||(done.status!==0&&done.status!==1))return null;
 const parts=String(done.stdout??"").split("\0"),found=new Set();
 for(let at=0;at+3<parts.length;at+=4)if(parts[at]===".gitignore"&&!parts[at+2].startsWith("!"))found.add(parts[at+3].replace(/\/$/u,""));
 return found;
}

/** 🏷️ The paths among `rels` below which git tracks at least one file (a tracked file is shared and never removed here); `null` when git does not answer. */
export function buildOutputsGitTrackedV1(worktree,rels,spawn=run){
 if(rels.length===0)return new Set();
 const done=spawn("git",["-c","core.fsmonitor=false","-C",worktree,"-c","core.quotepath=false","ls-files","--cached","-z","--",...rels.map(rel=>`:(literal)${rel}`)],{timeout:60_000,env:{...process.env,GIT_OPTIONAL_LOCKS:"0"}});
 if(done.error!==undefined||done.status!==0)return null;
 const files=String(done.stdout??"").split("\0").filter(file=>file!==""),held=new Set();
 for(const rel of rels)if(files.some(file=>file===rel||file.startsWith(`${rel}/`)))held.add(rel);
 return held;
}

/** 🔤️ The name of an `lsof -F` field with its `\xHH` escapes (every byte outside ASCII, so every path with an emoji) decoded back into UTF-8, so a held path is found whatever its name. */
const lsofUnescapeV1=text=>{
 if(!text.includes("\\x"))return text;
 const bytes=[];
 for(let index=0;index<text.length;){
  if(text[index]==="\\"&&text[index+1]==="x"&&/^[0-9a-fA-F]{2}$/u.test(text.slice(index+2,index+4))){bytes.push(parseInt(text.slice(index+2,index+4),16));index+=4;}
  else{const point=String.fromCodePoint(text.codePointAt(index));bytes.push(...Buffer.from(point,"utf8"));index+=point.length;}
 }
 return Buffer.from(bytes).toString("utf8");
};

/** 🕵️ The processes that hold a path of `paths` (the path or a file below it open, or a working directory or program image inside it) as `Map<path,pids>`, from one `lsof` run on macOS and Linux with `lsof` and from `/proc` on Linux without; `null` when the machine cannot tell (Windows, no `lsof` and no `/proc`, a run that ended without an answer), so a caller keeps everything it cannot prove unheld. */
export function buildOutputsHoldersV1(paths,platform=process.platform,spawn=run,timeout=60_000){
 if(paths.length===0)return new Map();
 const names=[];
 const lsof=platform==="win32"?undefined:spawn("lsof",["-n","-P","-F","pn"],{timeout});
 if(lsof!==undefined&&lsof.error===undefined&&String(lsof.stdout??"")!==""){
  let pid=0;
  for(const line of String(lsof.stdout).split("\n")){if(line.startsWith("p"))pid=Number(line.slice(1));else if(line.startsWith("n/"))names.push([lsofUnescapeV1(line.slice(1)),pid]);}
 }else if(platform==="linux"&&existsSync("/proc/self")){
  try{
   for(const entry of readdirSync("/proc")){
    if(!/^[0-9]+$/u.test(entry))continue;
    const pid=Number(entry);
    for(const link of ["cwd","exe"])try{names.push([readlinkSync(`/proc/${entry}/${link}`),pid]);}catch{}
    try{for(const fd of readdirSync(`/proc/${entry}/fd`))try{names.push([readlinkSync(`/proc/${entry}/fd/${fd}`),pid]);}catch{}}catch{}
   }
  }catch{return null;}
 }else return null;
 const held=new Map();
 for(const path of paths)held.set(path,[...new Set(names.filter(([name])=>name===path||name.startsWith(path+"/")).map(([,pid])=>pid))]);
 return held;
}

/** 🪤️ Removes a tree whose holders nobody can list (Windows) by trying: every path is first renamed beside itself, which an operating system refuses for a file or folder that a process holds open, and only a path that moved is deleted. A refused folder is entered and each child is tried alone, so every unheld part goes and every held part stays whole; nothing held is ever damaged, whatever holds it. Returns the number of paths that stayed (0 when the tree is gone), at most until `deadline`. */
export function buildOutputsTryRemoveV1(path,io={},deadline=Infinity){
 const {move=renameSync,erase=rmSync,list=readdirSync,stat=lstatSync,present=existsSync,pid=process.pid}=io;
 let stayed=0;
 const visit=current=>{
  if(Date.now()>=deadline){stayed++;return;}
  const tomb=`${current}.reap-${pid}`;
  try{move(current,tomb);}catch{
   let info;try{info=stat(current);}catch{return;}
   let items;try{items=info.isDirectory()&&!info.isSymbolicLink()?list(current):undefined;}catch{items=undefined;}
   if(items===undefined){stayed++;return;}
   stayed++;for(const item of items)visit(join(current,item));
   return;
  }
  try{erase(tomb,{recursive:true,force:true});}catch{}
  if(present(tomb))stayed++;
 };
 visit(path);
 return stayed;
}

/** 🔌️ The ports of a real machine: the root-`.gitignore` verdict and the tracked check through git, the holders through `lsof` or `/proc`, the removal of a tree (`rmSync`, links never followed). */
export function buildOutputsPortsV1(worktree,options={}){
 const {platform=process.platform,spawn=run}=options;
 return {
  ignored:rows=>buildOutputsGitIgnoredV1(worktree,rows.map(row=>row.rel),spawn),
  tracked:rels=>buildOutputsGitTrackedV1(worktree,rels,spawn),
  open:paths=>buildOutputsHoldersV1(paths,platform,spawn),
  remove:path=>rmSync(path,{recursive:true,force:true}),
  ...platform==="win32"?{tryRemove:path=>buildOutputsTryRemoveV1(path)}:{},
 };
}

/** 📏️ The disk use of a tree or file in bytes (allocated blocks, links not followed, no other device entered) and files, stopped at `deadline` with `partial`. */
export function buildOutputsSizeV1(path,deadline=Date.now()+30_000){
 let bytes=0,files=0,partial=false,device;
 try{const info=lstatSync(path);device=info.dev;if(!info.isDirectory())return {bytes:blocks(info),files:1,partial:false};}catch{return {bytes,files,partial};}
 const stack=[path];
 while(stack.length>0){
  if(Date.now()>=deadline){partial=true;break;}
  const directory=stack.pop();let items;try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const item of items){
   const child=join(directory,item.name);
   try{
    const info=lstatSync(child);
    if(item.isDirectory()){if(info.dev===device)stack.push(child);}else{bytes+=blocks(info);files++;}
   }catch{}
  }
 }
 return {bytes,files,partial};
}

/** ⏱️ Tells whether anything inside `path` (itself, a directory or a file below it) was written after `cutoffMs`; a walk that reaches `deadline` or cannot read a directory answers true, because unproven quiet is no quiet. */
export function buildOutputsTouchedV1(path,cutoffMs,deadline=Date.now()+30_000){
 const stack=[path];
 while(stack.length>0){
  if(Date.now()>=deadline)return true;
  const current=stack.pop();let info;try{info=lstatSync(current);}catch{continue;}
  if(info.mtimeMs>cutoffMs)return true;
  if(info.isDirectory())try{for(const item of readdirSync(current))stack.push(join(current,item));}catch{return true;}
 }
 return false;
}

/** 📍️ The candidates the replica boundary allows (`rows`, the `eligible` input of `buildOutputsCollectV1`): paths the root `.gitignore` ignores (or that lie below a ticket output folder) and below which git tracks nothing; `excluded` names the others with `replicated` (shared by the replica) or `tracked` (git tracks a file below). `unverified` is true, and nothing is eligible, when the ports did not answer; `partial` says the walk ended early. */
export function buildOutputsListV1(worktree,policy,ports,options={}){
 const found=buildOutputsDiscoverV1(worktree,policy,options);
 if(found.rows.length===0)return {rows:[],excluded:[],partial:found.partial,unverified:false};
 const ignored=ports.ignored(found.rows),tracked=ports.tracked(found.rows.map(row=>row.rel));
 if(ignored===null||tracked===null)return {rows:[],excluded:[],partial:found.partial,unverified:true};
 const reason=row=>!row.local&&!ignored.has(row.rel)?"replicated":tracked.has(row.rel)?"tracked":undefined;
 return {rows:found.rows.filter(row=>reason(row)===undefined),excluded:found.rows.filter(row=>reason(row)!==undefined).map(row=>({rel:row.rel,kind:row.kind,reason:reason(row)})),partial:found.partial,unverified:false};
}

/** 🧹️ Removes, or with `dryRun` only lists, the eligible build outputs that are old enough and unheld, oldest first, until `until()` says enough: every row is `removed`, `would-remove`, `failed` or `kept` with its bytes, and a kept row names why: `young` (something inside was written within `ageMilliseconds`), `held` (a process holds it, `holders` names the pids), `holders-unknown` (the machine cannot tell), `link` (the path is a link now), `remove-failed` (the removal failed), `attached` (a disk image that is mounted: kept above the floor, below it kept while `ports.release` names a holder in `error`), `attachment-unknown` (the machine cannot tell whether a disk image is mounted). A mounted disk image is judged by its holders, never by its write time, because a mounted volume rewrites its image all the time: below the floor (`pressure`) `ports.release` lets go of it (a plain detach, only when no process has a file open on the volume) and then it is removed like any output. Under `pressure` the newest outputs up to `budgetBytes` keep the full age, every older output beyond that budget needs only `budgetAgeMilliseconds` of quiet, so a host below its floor gives back least-recently-used outputs first. Stops between rows when `cancelled()` or `deadline` says so (`note` `cancelled` or `timed out`), reports each row to `progress({done,total,row})`, never touches anything outside `eligible`. */
export function buildOutputsCollectV1(worktree,policy,nowMs,ports,options){
 const {eligible,dryRun=false,pressure=false,until=()=>false,cancelled=()=>false,deadline=Date.now()+policy.collectMilliseconds,progress=()=>{}}=options,rows=[];
 const order=eligible.map(row=>{try{return {row,time:lstatSync(row.path).mtimeMs};}catch{return undefined;}}).filter(entry=>entry!==undefined).sort((left,right)=>left.time-right.time||(left.row.rel<right.row.rel?-1:1)).map(entry=>entry.row);
 const holders=order.length===0?new Map():ports.open(order.map(row=>row.path));
 let bytes=0,files=0,note,done=0;
 const sizes=new Map(),sized=path=>{if(!sizes.has(path))sizes.set(path,buildOutputsSizeV1(path,Math.min(deadline,Date.now()+policy.sizeMilliseconds)));return sizes.get(path);};
 const beyond=new Set();
 if(pressure&&policy.budgetBytes>0){let total=0;for(const row of [...order].reverse()){total+=sized(row.path).bytes;if(total>policy.budgetBytes)beyond.add(row);}}
 const ageOf=row=>beyond.has(row)?Math.min(policy.ageMilliseconds,policy.budgetAgeMilliseconds??policy.ageMilliseconds):policy.ageMilliseconds;
 for(const row of order){
  if(cancelled()){note="cancelled";break;}
  if(Date.now()>=deadline){note="timed out";break;}
  if(until())break;
  let info;try{info=lstatSync(row.path);}catch{continue;}
  const size=sized(row.path),keep=(reason,extra={})=>({rel:row.rel,kind:row.kind,bytes:size.bytes,files:size.files,state:"kept",reason,...extra}),cutoff=nowMs-ageOf(row);
  const erase=()=>{
   let failure;try{ports.remove(row.path);}catch(error){failure=String(error?.code??error?.message??error);}
   return existsSync(row.path)?keep("remove-failed",{state:"failed",error:failure??"the path is still there"}):{rel:row.rel,kind:row.kind,bytes:size.bytes,files:size.files,state:"removed"};
  };
  const attachment=row.kind!=="image"||ports.attachment===undefined?"detached":ports.attachment(row.path);
  let outcome;
  if(info.isSymbolicLink())outcome=keep("link");
  else if(attachment===null)outcome=keep("attachment-unknown");
  else if(attachment==="attached"){
   const why=pressure&&ports.release!==undefined?ports.release(row.path,dryRun):"the disk image is mounted and the free space is above its floor";
   outcome=why!==null&&why!==undefined?keep("attached",{error:why}):dryRun?{rel:row.rel,kind:row.kind,bytes:size.bytes,files:size.files,state:"would-remove"}:erase();
  }
  else if(info.isDirectory()?buildOutputsTouchedV1(row.path,cutoff,Math.min(deadline,Date.now()+policy.sizeMilliseconds)):info.mtimeMs>cutoff)outcome=keep("young");
  else if(holders===null&&ports.tryRemove===undefined)outcome=keep("holders-unknown");
  else if(holders===null&&dryRun)outcome={rel:row.rel,kind:row.kind,bytes:size.bytes,files:size.files,state:"would-remove"};
  else if(holders===null){
   let failure;try{ports.tryRemove(row.path);}catch(error){failure=String(error?.code??error?.message??error);}
   const left=existsSync(row.path)?buildOutputsSizeV1(row.path,Math.min(deadline,Date.now()+policy.sizeMilliseconds)):{bytes:0,files:0};
   const freed=Math.max(0,size.bytes-left.bytes);
   outcome=freed===0&&left.files>0?keep("in-use",failure===undefined?{}:{error:failure}):{rel:row.rel,kind:row.kind,bytes:freed,files:Math.max(0,size.files-left.files),state:"removed"};
  }
  else if((holders.get(row.path)??[]).length>0)outcome=keep("held",{holders:holders.get(row.path)});
  else if(dryRun)outcome={rel:row.rel,kind:row.kind,bytes:size.bytes,files:size.files,state:"would-remove"};
  else outcome=erase();
  if(outcome.state==="removed"||outcome.state==="would-remove"){bytes+=outcome.bytes;files+=outcome.files;}
  rows.push(outcome);done++;progress({done,total:order.length,row:outcome});
 }
 return {bytes,files,rows,...note===undefined?{}:{note}};
}
