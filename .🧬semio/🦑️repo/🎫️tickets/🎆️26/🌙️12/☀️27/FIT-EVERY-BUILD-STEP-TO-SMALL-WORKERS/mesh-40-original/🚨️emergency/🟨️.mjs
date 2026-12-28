/** 🚨️ Reclaims unheld rebuildable caches below the emergency floor. Mounted partitions are released without force before being moved, and remain at their original path if release fails. Node built-ins allow the same collector to run in the mesh and repository gate.
 * @see ../🧬️schema/🔣️.json
 * @see ../../../../../📚️library/🏗️build/🧺️fleet-collect/🧱️repository-partitions/🟦️.ts */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,lstatSync,readFileSync,readdirSync,realpathSync,renameSync,rmdirSync,statSync,unlinkSync} from "node:fs";
import {basename,dirname,isAbsolute,join,sep} from "node:path";

const blocks=info=>info.blocks===undefined?info.size:info.blocks*512;
const under=(path,root)=>path===root||path.startsWith(root+sep);

/** 🔎️ The open files of a `lsof -n -P -Fpcfn` listing: one row per open path with the pid and command of its process and the descriptor (`cwd`, `txt`, a number). */
export function emergencyParseOpenV1(text){
 const rows=[];let pid=null,command="",fd="";
 for(const line of text.split("\n")){
  if(/^p\d+$/u.test(line)){pid=Number(line.slice(1));command="";}
  else if(line.startsWith("c"))command=line.slice(1);
  else if(line.startsWith("f"))fd=line.slice(1);
  else if(line.startsWith("n")&&pid!==null)rows.push({pid,command,fd,path:line.slice(1)});
 }
 return rows;
}

/** 👥️ The live processes that hold a file at or below one of `roots` (the listing only names live processes, `self` is never a holder), sorted. A row whose descriptor is `cwd` is only a reference to a directory vnode, which a rename and a removal do not disturb, so it does not hold; an open file, a mapped file or a binary being executed (`txt`) does. */
export const emergencyHoldersV1=(rows,roots,self=[],includeCwd=false)=>[...new Set(rows.filter(row=>(includeCwd||row.fd!=="cwd")&&!self.includes(row.pid)&&roots.some(root=>under(row.path,root))).map(row=>row.pid))].sort((left,right)=>left-right);

/** 📍️ The processes that only have their working directory at or below one of `roots` and hold no file there, as `pid command` texts. */
export const emergencyCwdOnlyV1=(rows,roots,self=[])=>{const blocking=new Set(emergencyHoldersV1(rows,roots,self));return [...new Set(rows.filter(row=>row.fd==="cwd"&&!blocking.has(row.pid)&&!self.includes(row.pid)&&roots.some(root=>under(row.path,root))).map(row=>`${row.pid} ${row.command}`))].sort();};

/** 🚨️ The critical floor: the smaller of `maximumBytes` and `volumeBasisPoints` of the volume (`null` volume: `maximumBytes`). */
export const emergencyCriticalFloorV1=(critical,volumeBytes)=>Math.min(critical.maximumBytes,volumeBytes===null||volumeBytes===undefined?critical.maximumBytes:Math.floor(volumeBytes*critical.volumeBasisPoints/10000));

/** 🔎️ The process table of a `ps -axo pid=,ppid=,command=` listing as `{pid,parent,command}` rows. */
export function emergencyParseTableV1(text){
 return text.split("\n").map(line=>/^\s*(\d+)\s+(\d+)\s+(.*)$/u.exec(line)).filter(match=>match!==null).map(match=>({pid:Number(match[1]),parent:Number(match[2]),command:match[3]}));
}

/** 🏷️ Whether a process is repository work that may be ended below the critical floor: the process or an ancestor matches a root (bun of the repository runtime, the build scheduler) or the process matches an identity (a script, cargo or a test binary of the workspace), and neither it nor an ancestor is a never (the replica, its sidecars, the mesh, the healer, the fleet entry), a foreign command (an agent, a terminal, an editor, the ssh gate) or one of `self` (this process and its ancestors). The patterns are those of the memory warden, so the same processes are meant. Answers `repo` or the reason it is not: `foreign`, `protected`, `unknown`.
 * @see ../../../../../📚️library/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json */
export function emergencyClassifyV1(table,pid,critical,workspace,self=[]){
 const byPid=new Map(table.map(row=>[row.pid,row])),escaped=workspace.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&"),build=list=>list.flatMap(source=>{try{return [new RegExp(source.replaceAll("<workspace>",escaped),"u")];}catch{return [];}});
 const roots=build(critical.roots),identities=build(critical.identities),never=build([...critical.never,...critical.foreign]),chain=[];
 for(let at=byPid.get(pid);at!==undefined&&at.pid>1&&chain.length<256&&!chain.some(row=>row.pid===at.pid);at=byPid.get(at.parent))chain.push(at);
 if(chain.length===0)return "unknown";
 if(chain.some(row=>self.includes(row.pid)))return "protected";
 if(chain.some(row=>never.some(pattern=>pattern.test(row.command))))return "foreign";
 return chain.some(row=>roots.some(pattern=>pattern.test(row.command)))||identities.some(pattern=>pattern.test(chain[0].command))?"repo":"foreign";
}

/** 🔒️ The lease database of a resource (`<sha256 of the resource>.sqlite`, the name `resourceLeasePathV1` derives). */
export const emergencyLeaseNameV1=resource=>`${createHash("sha256").update(resource).digest("hex")}.sqlite`;

/** 🧾️ The resource texts that start with `prefix` inside the bytes of a lease database. */
export function emergencyResourcesV1(text,prefix){
 const found=[];let at=text.indexOf(prefix);
 while(at>=0){let end=at+prefix.length;while(end<text.length&&text.charCodeAt(end)>=32&&text.charCodeAt(end)!==127)end++;found.push(text.slice(at,end));at=text.indexOf(prefix,end);}
 return found;
}

/** 🔒️ Whether a live lease covers a partition: a lease database of the lease directory that a live process holds open and whose resource names the partition (or a path below it), or a queue of the partition's own lease with a ticket younger than `queueFreshMs`. `held` is the resource texts of the held databases, `queued` the resources whose queue directory holds a fresh ticket. */
export function emergencyLeaseLiveV1(directories,prefix,held,queued){
 return directories.some(directory=>held.some(resource=>resource.startsWith(prefix)&&under(resource.slice(prefix.length),directory))||queued.some(resource=>resource===prefix+directory||resource===emergencyLeaseNameV1(prefix+directory).replace(/\.sqlite$/u,"")));
}

/** 🧮️ The pure plan: nothing unless `freeBytes` is below `floorBytes`; otherwise, largest first, every item is kept (`held`, `leased`, `holders-unknown`, `leases-unknown`), skipped (`absent`, `not-needed` once the bytes that go at once reach `targetBytes`) or taken (`retain` a partition aside, `release` a volume of a partition that is already aside, `empty` a tree or an unmounted partition that is already aside); `immediate` says whether the bytes are free at once (a mounted volume frees them at the next restart). `holders` and `leased` are `null` when they could not be read; below the critical floor (`critical`) a holder list whose every process is repository work (`cancellable` true) does not keep the item and marks the step `cancel`, a foreign one (`cancellable` false) keeps it as `foreign`.
 * @see ../🧪️tests/🧫️fixtures/🔣️.json */
export function emergencyPlanV1(input){
 const {freeBytes,floorBytes,targetBytes,critical=false}=input;
 if(freeBytes===null||freeBytes>=floorBytes)return {active:false,items:[],projectedFreeBytes:freeBytes};
 let projected=freeBytes;const items=[];
 for(const item of [...input.items].sort((left,right)=>right.bytes-left.bytes||(left.id<right.id?-1:1))){
  const row=(action,reason,immediate=false)=>items.push({id:item.id,action,reason,immediate});
  if(!item.exists)row("skip","absent");
  else if(item.holders===null)row("keep","holders-unknown");
  else if(item.holders.length>0&&!(critical&&item.cancellable===true))row("keep",critical&&item.cancellable===false?"foreign":"held");
  else if(item.leased===null)row("keep","leases-unknown");
  else if(item.leased)row("keep","leased");
  else if(projected>=targetBytes)row("skip","not-needed");
  else{const immediate=!item.mounted;row(item.kind==="partition"?"retain":item.kind==="retained"&&item.mounted?"release":"empty",immediate?"taken":"mounted",immediate);if(item.holders.length>0)items.at(-1).cancel=true;if(immediate)projected+=item.bytes;}
 }
 return {active:true,items,projectedFreeBytes:projected};
}

/** 🗂️ Whether an entry of a worktree cache ledger tree goes below the hard floor even though it is not aged: the declared age applies below the reclaim trigger, `cacheAgeMs` and `minimumBytes` below the hard floor. */
export const emergencyCacheVerdictV1=({active,bytes,ageMs,normalAgeMs},policy)=>ageMs>=normalAgeMs?"aged":active&&ageMs>=policy.worktreeCacheAgeMilliseconds&&bytes>=policy.worktreeCacheMinimumBytes?"emergency":"kept";

/** 🏷️ The sibling name a partition is set aside under: `birth-` and the first digest characters of the sha256 of its path and stamp. */
export const emergencySiblingV1=(directory,stamp,prefix,characters)=>prefix+createHash("sha256").update(`${directory}\0${stamp}`).digest("hex").slice(0,characters);

/** 🔌️ The real ports: free space, the open files and mounts of the machine (`null` where they cannot be read, as on Windows), sizes, the lease databases held open, the release of a mounted volume and the removal of a tree. */
export function emergencyPortsV1(policy,free,environment=process.env){
 const run=(program,args,timeout)=>spawnSync(program,args,{encoding:"utf8",timeout,maxBuffer:256*2**20,windowsHide:true});
 let cache;
 const open=()=>{
  if(cache!==undefined)return cache;
  if(process.platform==="win32")return cache=null;
  const ran=run("lsof",["-n","-P","-Fpcfn"],policy.holdersMilliseconds);
  return cache=ran.error!==undefined||(ran.status!==0&&ran.status!==1)||String(ran.stdout??"").length===0?null:emergencyParseOpenV1(ran.stdout);
 };
 const mounts=()=>{const ran=run(process.platform==="win32"?"cmd":"mount",process.platform==="win32"?["/c","exit","0"]:[],policy.holdersMilliseconds);return ran.status!==0||process.platform==="win32"?null:ran.stdout.split("\n").map(line=>/^(\S+) on (.+?) (?:\(|type )/u.exec(line)).filter(match=>match!==null).map(match=>({device:match[1],path:match[2]}));};
 return {
  free,
  fresh:()=>{cache=undefined;},
  open,
  mounts,
  attachments:()=>{
   try{
    if(process.platform==="darwin"){
     const info=run("/usr/bin/hdiutil",["info","-plist"],policy.holdersMilliseconds);if(info.status!==0||info.error)return null;
     const converted=spawnSync("/usr/bin/plutil",["-convert","json","-o","-","--","-"],{input:info.stdout,encoding:"utf8",timeout:policy.holdersMilliseconds,maxBuffer:256*2**20,windowsHide:true});if(converted.status!==0||converted.error)return null;
     const images=JSON.parse(converted.stdout).images;if(!Array.isArray(images)||images.some(row=>!row||typeof row["image-path"]!=="string"||!isAbsolute(row["image-path"])))return null;return images.map(row=>row["image-path"]);
    }
    if(process.platform==="linux"){
     const info=run("losetup",["--json","--list","--output","BACK-FILE"],policy.holdersMilliseconds);if(info.status!==0||info.error)return null;
     const images=JSON.parse(info.stdout).loopdevices;if(!Array.isArray(images)||images.some(row=>!row||typeof row["back-file"]!=="string"||!isAbsolute(row["back-file"])))return null;return images.map(row=>row["back-file"]);
    }
   }catch{}return null;
  },
  self:[process.pid,process.ppid],
  table:()=>{if(process.platform==="win32")return null;const ran=run("ps",["-axo","pid=,ppid=,command="],policy.holdersMilliseconds);return ran.status===0?emergencyParseTableV1(ran.stdout):null;},
  wait:ms=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,ms);},
  alive:pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}},
  signal:(pid,name)=>{try{process.kill(pid,name);return true;}catch{return false;}},
  umount:device=>{const ran=run("umount",[device],policy.releaseMilliseconds);return ran.status===0;},
  size:(path,deadline)=>{
   let bytes=0,files=0,partial=false;const stack=[path];let device;
   try{const info=lstatSync(path);device=info.dev;if(!info.isDirectory())return {bytes:blocks(info),files:1,partial};}catch{return {bytes,files,partial};}
   while(stack.length>0){
    if(Date.now()>deadline){partial=true;break;}
    const directory=stack.pop();let items;try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
    for(const item of items){const child=join(directory,item.name);try{const info=lstatSync(child);if(item.isDirectory()){if(info.dev===device)stack.push(child);}else{bytes+=blocks(info);files++;}}catch{}}
   }
   return {bytes,files,partial};
  },
  device:path=>{try{return lstatSync(path).dev;}catch{return undefined;}},
  stamp:path=>{try{const info=lstatSync(path,{bigint:true});return [info.dev,info.ino,info.mode].join(":");}catch{return "";}},
  list:path=>{try{return readdirSync(path,{withFileTypes:true});}catch{return [];}},
  listKnown:path=>{try{return readdirSync(path,{withFileTypes:true});}catch{return null;}},
  read:path=>{try{return readFileSync(path,"utf8");}catch{return "";}},
  readKnown:path=>{try{return readFileSync(path,"utf8");}catch{return null;}},
  mtime:path=>{try{return statSync(path).mtimeMs;}catch{return 0;}},
  realpath:path=>{try{return realpathSync(path);}catch{return path;}},
  exists:path=>existsSync(path),
  rename:(from,to)=>renameSync(from,to),
  empty:(path,deadline,cancelled)=>{
   let bytes=0,files=0,done=true;
   const walk=directory=>{
    let items;try{items=readdirSync(directory,{withFileTypes:true});}catch{return false;}
    for(const item of items){
     if(cancelled()||Date.now()>=deadline){done=false;return false;}
     const child=join(directory,item.name);
     try{
      const info=lstatSync(child);
      if(info.isDirectory()){if(!walk(child))return false;rmdirSync(child);}
      else{unlinkSync(child);bytes+=blocks(info);files++;}
     }catch{done=false;return false;}
    }
    return true;
   };
   walk(path);
   return {bytes,files,done};
  },
  remove:path=>{try{rmdirSync(path);return true;}catch{return false;}}
 };
}

/** 🔌️ The lease databases of the lease directory that a live process holds open, as resource texts, and the resources whose queue holds a fresh ticket; `null` when the directory cannot be read (nothing is then known about the leases). */
export function emergencyLeasesV1(worktree,policy,ports,nowMs){
 const directory=join(worktree,policy.nativeRoot,...policy.leaseDirectory),partition=join(worktree,policy.nativeRoot,...policy.leasePartitionDirectory),nested=join(partition,...policy.leaseMountedDirectory),rows=ports.open();
 const image=ports.exists(join(partition,policy.leaseMountedBacking)),directoryBacking=ports.exists(join(partition,policy.leaseDirectoryBacking));
 if(rows===null||ports.exists(join(partition,policy.leaseReceipt))&&(!ports.exists(nested)||!image&&!directoryBacking||image&&(ports.device(nested)===undefined||ports.device(nested)===ports.device(partition))))return null;
 const directories=[directory,nested].filter(path=>ports.exists(path));
 const files=new Set(rows.filter(row=>directories.some(path=>under(row.path,path))&&/^[a-f0-9]{64}\.sqlite(?:-(?:journal|wal|shm))?$/u.test(basename(row.path))).map(row=>row.path.replace(/-(journal|wal|shm)$/u,"")));
 const held=[],queued=[];for(const file of files){const content=ports.readKnown(file);if(content===null)return null;held.push(...emergencyResourcesV1(content,policy.leaseResourcePrefix));queued.push(basename(file).replace(/\.sqlite$/u,""));}
 for(const directory of directories){const entries=ports.listKnown(directory);if(entries===null)return null;for(const item of entries)if(item.isDirectory()&&item.name.endsWith(".queue")){
  const queue=join(directory,item.name),tickets=ports.listKnown(queue);if(tickets===null)return null;
  if(tickets.some(ticket=>nowMs-ports.mtime(join(queue,ticket.name))<policy.leaseQueueFreshMilliseconds))queued.push(item.name.replace(/\.queue$/u,""));
 }}
 return {held,queued,known:true};
}

/** 🚨️ Plans and reclaims candidates until the target is met, rechecking identity, holders and leases before each move. */
export function emergencyCollectV1(request,ports,say=()=>{}){
 const {worktree,policy,floorBytes,targetBytes,nowMs,deadline,dryRun=false,cancelled=()=>false,volumeBytes=null,audit=()=>{}}=request,free=ports.free,rows=[];
 const start=free();
 if(start===null||start>=floorBytes)return {active:false,rows,bytes:0,files:0,projectedFreeBytes:start};
 const criticalBytes=emergencyCriticalFloorV1(policy.critical,volumeBytes),critical=start<criticalBytes,table=critical?ports.table():null,root=join(worktree,policy.nativeRoot),mounts=ports.mounts(),listing=ports.open(),open=listing===null?null:listing.filter(row=>row.fd==="cwd"||!policy.releaseCommands.includes(row.command)),leases=emergencyLeasesV1(worktree,policy,ports,nowMs);
 const aside=[...new Set(policy.partitions.map(row=>join(root,...row.directory.slice(0,-1))))].flatMap(parent=>ports.list(parent).filter(row=>row.isDirectory()&&row.name.startsWith(request.prefix)).map(row=>({id:row.name,kind:"retained",path:join(parent,row.name)}))),candidates=[...policy.partitions.map(row=>({id:row.id,kind:"partition",path:join(root,...row.directory)})),...aside,...policy.trees.map(row=>({id:row.id,kind:"tree",path:join(worktree,row.root,...row.directory)}))];
 const items=candidates.map(row=>{
  const exists=ports.exists(row.path),real=exists?ports.realpath(row.path):row.path,names=[...new Set([row.path,real])];
  const mounted=exists&&row.kind!=="tree"&&((mounts??[]).some(mount=>names.some(name=>under(mount.path,name)))||ports.device(join(row.path,"m"))!==undefined&&ports.device(join(row.path,"m"))!==ports.device(row.path));
  const holders=open===null?null:emergencyHoldersV1(open,names,ports.self,mounted),leased=leases===null?null:emergencyLeaseLiveV1(names,policy.leaseResourcePrefix,leases.held,leases.queued),taken=holders!==null&&leased===false&&(holders.length===0||critical),size=exists?ports.size(row.path,Math.min(deadline,Date.now()+(taken?policy.sizeMilliseconds:policy.sizeKeptMilliseconds))):{bytes:0,files:0};
  const blockers=holders===null?[]:holders.map(pid=>({pid,command:(listing??[]).find(entry=>entry.pid===pid)?.command??"",kind:table===null?"unknown":emergencyClassifyV1(table,pid,policy.critical,worktree,ports.self)})),cancellable=critical&&holders!==null&&holders.length>0&&table!==null?blockers.every(entry=>entry.kind==="repo")?true:blockers.some(entry=>entry.kind==="foreign"||entry.kind==="protected")?false:undefined:undefined;
  return {...row,exists,names,stamp:exists?ports.stamp(row.path):"",bytes:size.bytes,files:size.files,mounted,holders,blockers,cancellable,cwd:open===null?[]:emergencyCwdOnlyV1(open,names,ports.self),cwdPids:open===null?[]:[...new Set(open.filter(entry=>entry.fd==="cwd"&&!ports.self.includes(entry.pid)&&names.some(name=>under(entry.path,name))).map(entry=>entry.pid))],who:open===null?"":[...new Set(open.filter(row=>(mounted||row.fd!=="cwd")&&!ports.self.includes(row.pid)&&names.some(name=>under(row.path,name))).slice(0,8).map(row=>`${row.pid} ${row.command} ${row.fd??""} ${names.map(name=>row.path.startsWith(name)?row.path.slice(name.length):"").find(rest=>rest!=="")??row.path}`.replace(/\s+/gu," ").slice(0,160)))].join("; "),leased};
 });
 const plan=emergencyPlanV1({freeBytes:start,floorBytes,targetBytes,critical,items:items.map(({id,kind,bytes,exists,mounted,holders,leased,cancellable})=>({id,kind,bytes,exists,mounted,holders,leased,cancellable}))});
 const gib=bytes=>`${Math.round(bytes/2**30*100)/100} GiB`;
 let bytes=0,files=0,note,ended=[];
 const push=(item,state,key,params,freed=0,extra={})=>{const row={id:item.id,kind:item.kind,state,bytes:item.bytes,freedBytes:freed,key,params:{name:item.id,size:gib(item.bytes),...params},...ended.length>0?{cancelled:ended}:{},...item.cwd.length>0?{cwd:{key:"mesh.emergency-cwd",params:{name:item.id,holders:item.cwd.join(", ")}}}:{},...extra};rows.push(row);say(row);return row;};
 for(const step of plan.items){
  const item=items.find(row=>row.id===step.id);
  if(step.action==="skip"){if(step.reason==="not-needed")push(item,"not-needed","mesh.emergency-not-needed",{});continue;}
  if(step.action==="keep"){push(item,"kept",`mesh.emergency-${step.reason==="held"?"held":step.reason}`,{holders:item.who});continue;}
  const current=free();
  if(current!==null&&current>=targetBytes){push(item,"not-needed","mesh.emergency-not-needed",{});continue;}
  if(cancelled()){note="cancelled";break;}
  if(Date.now()>=deadline){note="timed out";break;}
  if(dryRun){push(item,"would-remove","mesh.emergency-would-remove",{});continue;}
  ended=[];
  const extra=critical&&item.mounted&&table!==null?item.cwdPids.filter(pid=>!item.blockers.some(entry=>entry.pid===pid)&&emergencyClassifyV1(table,pid,policy.critical,worktree,ports.self)==="repo").map(pid=>({pid,command:(listing??[]).find(entry=>entry.pid===pid)?.command??""})):[];
  if(step.cancel===true||extra.length>0){
   let failed;
   for(const blocker of [...step.cancel===true?item.blockers:[],...extra]){
    const command=(table?.find(entry=>entry.pid===blocker.pid)?.command??blocker.command).replace(/\s+/gu," ").slice(0,160);
    ports.signal(blocker.pid,"SIGTERM");
    const until=Date.now()+policy.critical.graceMilliseconds;while(ports.alive(blocker.pid)&&Date.now()<until)ports.wait(100);
    if(ports.alive(blocker.pid)){ports.signal(blocker.pid,"SIGKILL");const end=Date.now()+policy.critical.waitMilliseconds;while(ports.alive(blocker.pid)&&Date.now()<end)ports.wait(100);}
    if(ports.alive(blocker.pid)){failed=blocker.pid;audit({event:"emergency-cancel-failed",pid:blocker.pid,command,partition:item.id,bytes:item.bytes});push(item,"kept","mesh.emergency-cancel-failed",{pid:blocker.pid,command});break;}
    ended.push({pid:blocker.pid,command,bytes:item.bytes,free:gib(start).replace(" GiB",""),critical:gib(criticalBytes).replace(" GiB","")});audit({event:"emergency-cancelled",pid:blocker.pid,command,partition:item.id,bytes:item.bytes});
   }
   if(failed!==undefined)continue;
   ports.fresh();
  }
  const safe=(afterRelease=false)=>{
   ports.fresh();
   if(!item.stamp||ports.stamp(item.path)!==item.stamp)return false;
   if(item.kind!=="tree"){const observed=ports.mounts();if(observed===null||(!item.mounted||afterRelease)&&observed.some(mount=>item.names.some(name=>under(mount.path,name))))return false;if(!item.mounted||afterRelease){const attached=ports.attachments();if(attached===null||attached.some(path=>item.names.some(name=>under(path,name)||under(ports.realpath(path),ports.realpath(name)))))return false;}}
   const fresh=ports.open(),currentLeases=emergencyLeasesV1(worktree,policy,ports,Date.now());
   if(fresh===null||currentLeases===null)return false;
   const relevant=fresh.filter(row=>row.fd==="cwd"||!policy.releaseCommands.includes(row.command));
   return emergencyHoldersV1(relevant,item.names,ports.self,item.mounted).length===0&&!emergencyLeaseLiveV1(item.names,policy.leaseResourcePrefix,currentLeases.held,currentLeases.queued);
  };
  if(!safe()){push(item,"kept","mesh.emergency-held",{holders:item.who});continue;}
  if(item.kind==="tree"){
   const done=ports.empty(item.path,deadline,cancelled);bytes+=done.bytes;files+=done.files;
   push(item,done.done?"removed":"timed-out",done.done?"mesh.emergency-removed":"mesh.emergency-timed-out",{sibling:item.id},done.bytes);
   if(!done.done){note=cancelled()?"cancelled":"timed out";break;}
   continue;
  }
  const sibling=item.kind==="retained"?item.id:emergencySiblingV1(item.path,ports.stamp(item.path),request.prefix,policy.identityDigestCharacters),destination=join(dirname(item.path),sibling);
  let released=false;
  if(item.mounted){
   const currentMounts=ports.mounts(),previous=mounts?.filter(mount=>item.names.some(name=>under(mount.path,name)))??[],current=currentMounts?.filter(mount=>item.names.some(name=>under(mount.path,name)))??[];
   if(currentMounts===null||current.length!==previous.length||current.some(mount=>!previous.some(prior=>prior.path===mount.path&&prior.device===mount.device))){push(item,"kept","mesh.emergency-held",{holders:item.who});continue;}
   try{released=emergencyReleaseV1(item,item.path,currentMounts,ports,policy,deadline);}catch{released=false;}
   if(!released){push(item,"retained-mounted","mesh.emergency-retained-mounted",{sibling:item.id},0);continue;}
   if(!safe(true)){push(item,"kept","mesh.emergency-held",{holders:item.who});continue;}
  }
  if(item.kind!=="retained"){
   if(ports.exists(destination)){push(item,"failed","mesh.emergency-failed",{error:"the sibling name is taken"});continue;}
   try{ports.rename(item.path,destination);}catch(error){push(item,"failed","mesh.emergency-failed",{error:String(error?.code??error?.message??error)});continue;}
  }
  const attached=ports.attachments();if(attached===null||attached.some(path=>[...item.names,destination].some(name=>under(path,name)||under(ports.realpath(path),ports.realpath(name))))){push(item,"kept","mesh.emergency-held",{holders:item.who});continue;}
  const done=ports.empty(destination,deadline,cancelled);bytes+=done.bytes;files+=done.files;
  if(done.done)ports.remove(destination);
  push(item,done.done?"removed":"timed-out",done.done?(released?"mesh.emergency-released":"mesh.emergency-removed"):"mesh.emergency-timed-out",{sibling},done.bytes);
  if(!done.done){note=cancelled()?"cancelled":"timed out";break;}
 }
 return {active:true,rows,bytes,files,note,projectedFreeBytes:plan.projectedFreeBytes};
}

/** 🔓️ Releases a partition's mounted volumes without force, deepest first, and waits for its image helpers. */
export function emergencyReleaseV1(item,destination,mounts,ports,policy,deadline){
 if(mounts===null||policy.releaseCommands.length===0)return false;
 const below=mounts.filter(mount=>item.names.some(name=>under(mount.path,name))).sort((left,right)=>right.path.length-left.path.length);
 if(below.length===0)return false;
 const backing=ports.list(destination).filter(row=>row.isFile()).map(row=>({path:join(destination,row.name),original:join(item.path,row.name),bytes:blocks(lstatSync(join(destination,row.name)))})).filter(row=>row.bytes>=policy.backingMinimumBytes);
 ports.fresh();
 for(const mount of below)if(!ports.umount(mount.device))return false;
 ports.fresh();
  const rows=ports.open();if(rows===null)return false;
  const helpers=[...new Set(rows.filter(row=>backing.some(file=>row.path===file.path||row.path===file.original)&&policy.releaseCommands.includes(row.command)).map(row=>row.pid))];
 for(const pid of helpers)ports.signal(pid,"SIGTERM");
 const until=Math.min(deadline,Date.now()+policy.releaseMilliseconds);
 while(helpers.some(pid=>ports.alive(pid))&&Date.now()<until)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,200);
 return !helpers.some(pid=>ports.alive(pid));
}
