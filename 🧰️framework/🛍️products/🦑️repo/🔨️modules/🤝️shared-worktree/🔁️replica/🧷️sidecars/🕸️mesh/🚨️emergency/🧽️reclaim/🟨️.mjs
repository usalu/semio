/** 🧽️ The extra emergency actions of the disk collector below the hard floor (`Policy.disk.emergency.snapshots`, `caches`, `lost`, `runs`, `rustContents` of the mesh schema): thinning the local snapshots of the volume with `tmutil thinlocalsnapshots`, retiring the retired overlay volume `~/.lv` (`Policy.disk.emergency.overlayVolume`: unmounting it with plain `umount` while no process holds a file below it and no land session is live, then removing its backing images, rebuildable bases and mirrors), emptying the closed list of well-known rebuildable tool caches that no process holds and that nothing wrote for `cacheAgeMilliseconds`, removing the idle entries inside the mounted Rust compiler partition `.cache/b/r/m` (build and target sessions, unit lanes) that no process holds, no lease covers and nothing wrote for `rustContents.idleMilliseconds`, and removing the old rounds of the replica lost-and-found and old run records. Nothing outside the lists is touched, nothing is followed through a link.
 * @see ../../🧬️schema/🔣️.json
 * @see ../🟨️.mjs
 * @see ./🧪️tests/🟦️.ts */
import {spawnSync} from "node:child_process";
import {chmodSync,lstatSync,readFileSync,readdirSync,unlinkSync} from "node:fs";
import {join} from "node:path";
import {emergencyHoldersV1,emergencyLeaseLiveV1,emergencyLeasesV1,emergencyParseOpenV1} from "../🟨️.mjs";

const DAY=86_400_000;

/** 📸️ The arguments of `tmutil thinlocalsnapshots <mount> <bytes> <urgency>`: the bytes still needed to reach the target, between `minimumBytes` and `maximumBytes`; `null` when the free space is unknown. */
export const reclaimThinArgsV1=(policy,freeBytes,targetBytes)=>freeBytes===null||freeBytes===undefined?null:["thinlocalsnapshots",policy.mount,String(Math.min(policy.maximumBytes,Math.max(policy.minimumBytes,targetBytes-freeBytes))),String(policy.urgency)];

/** ⚖️️ Whether an entry goes: `take`, else why it stays (`holders-unknown`, `held`, `timed-out`, `young`). `holders` is the list of pids or `null`, `newestMs` the newest write inside and `partial` whether looking for it ran out of time. */
export const reclaimVerdictV1=(input,ageMilliseconds)=>input.holders===null?"holders-unknown":input.holders.length>0?"held":input.partial?"timed-out":input.nowMs-input.newestMs<ageMilliseconds?"young":"take";

/** 🗓️ Whether a closed-list cache applies to a platform: no `platforms` means all. */
export const reclaimCacheAppliesV1=(cache,platform)=>cache.platforms===undefined||cache.platforms.includes(platform);

/** 🔌️ The ports of this machine on top of the emergency ports: the newest write below a path, the thinning call and the snapshot dates. */
export const reclaimPortsV1=(base,policy)=>({
 ...base,
 newest:(path,deadline,youngerThan)=>{
  let newest=0,partial=false;const stack=[path];
  try{newest=lstatSync(path).mtimeMs;}catch{return {newestMs:0,partial:false,missing:true};}
  while(stack.length>0&&newest<youngerThan){
   if(Date.now()>deadline){partial=true;break;}
   const directory=stack.pop();let items;try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
   for(const item of items){const child=join(directory,item.name);try{const info=lstatSync(child);if(info.mtimeMs>newest)newest=info.mtimeMs;if(item.isDirectory())stack.push(child);}catch{}}
  }
  return {newestMs:newest,partial};
 },
 empty:(path,deadline,cancelled)=>{
  const first=base.empty(path,deadline,cancelled);if(first.done)return first;
  const open=directory=>{try{chmodSync(directory,0o700);for(const item of readdirSync(directory,{withFileTypes:true}))if(item.isDirectory())open(join(directory,item.name));}catch{}};
  open(path);const second=base.empty(path,deadline,cancelled);return {bytes:first.bytes+second.bytes,files:first.files+second.files,done:second.done};
 },
 isLink:path=>{try{return lstatSync(path).isSymbolicLink();}catch{return false;}},
 machine:worktree=>{try{return JSON.parse(readFileSync(join(worktree,".cache","f","machine.json"),"utf8"));}catch{return null;}},
 thin:args=>{const ran=spawnSync(policy.snapshots.command,args,{encoding:"utf8",timeout:policy.snapshots.milliseconds,windowsHide:true});return {status:ran.status,error:String(ran.stderr||ran.error?.message||"").trim().slice(0,200)};},
 mountsOf:()=>{const ran=spawnSync("/sbin/mount",[],{encoding:"utf8",timeout:policy.overlayVolume.milliseconds,windowsHide:true});return ran.status===0?String(ran.stdout).split("\n").map(line=>/^(\S+) on (.+?) \(/u.exec(line)).filter(match=>match!==null).map(match=>({device:match[1],path:match[2]})):null;},
 unlink:path=>unlinkSync(path),
 allocated:path=>{try{const info=lstatSync(path);return info.blocks===undefined?info.size:info.blocks*512;}catch{return 0;}},
 lockPid:path=>{try{return Number(readFileSync(join(path,"pid"),"utf8"));}catch{return 0;}},
 dates:()=>{const ran=spawnSync(policy.snapshots.command,["listlocalsnapshotdates",policy.snapshots.mount],{encoding:"utf8",timeout:policy.snapshots.milliseconds,windowsHide:true});return ran.status===0?String(ran.stdout).split("\n").filter(line=>/^\d{4}-\d{2}-\d{2}-\d{6}$/u.test(line.trim())):null;}
});

const mib=bytes=>`${Math.round(bytes/2**20)} MiB`;

/** 📸️ Thins the local snapshots of the volume (macOS only): a row `local-snapshots` with the bytes that came back. */
export function reclaimSnapshotsV1(request,ports,say=()=>{}){
 const {policy,floorBytes,targetBytes}=request,rows=[];
 if(request.platform!=="darwin"||ports.free()===null||ports.free()>=floorBytes)return {active:false,rows,bytes:0,files:0};
 const name=policy.snapshots.mount,dates=ports.dates(),before=ports.free(),row=(state,bytes,key,params)=>{const value={id:"local-snapshots",kind:"snapshots",state,bytes,freedBytes:bytes,key,params};rows.push(value);say(value);};
 if(dates===null||dates.length===0){row("absent",0,dates===null?"mesh.emergency-thin-failed":"mesh.emergency-thin-none",dates===null?{name,error:"tmutil"}:{name});return {active:true,rows,bytes:0,files:0};}
 const args=reclaimThinArgsV1(policy.snapshots,before,targetBytes);
 if(request.dryRun===true){row("would-remove",0,"mesh.emergency-thin-would",{name,count:String(dates.length),size:mib(Number(args[2]))});return {active:true,rows,bytes:0,files:0};}
 const ran=ports.thin(args),after=ports.free(),freed=Math.max(0,(after??before)-before);
 if(ran.status!==0)row("failed",0,"mesh.emergency-thin-failed",{name,error:ran.error||`exit ${ran.status}`});
 else row("thinned",freed,"mesh.emergency-thinned",{name,count:String(dates.length),asked:mib(Number(args[2])),freed:mib(freed)});
 return {active:true,rows,bytes:freed,files:0};
}

/** 🧰️ Empties the well-known tool caches of `policy.caches` (paths below the home directory), one row per existing cache. */
export function reclaimCachesV1(request,ports,say=()=>{}){
 const {policy,floorBytes}=request,rows=[],open=ports.open();let bytes=0,files=0,note;
 if(ports.free()===null||ports.free()>=floorBytes)return {active:false,rows,bytes,files};
 for(const cache of policy.caches){
  if(request.cancelled?.()){note="cancelled";break;}
  if(Date.now()>=request.deadline){note="timed out";break;}
  if(ports.free()>=request.targetBytes)break;
  if(!reclaimCacheAppliesV1(cache,request.platform))continue;
  const path=join(request.home,...cache.path);if(!ports.exists(path))continue;
  const age=Math.floor(policy.cacheAgeMilliseconds/60_000),sized=ports.size(path,Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds));
  const row=(state,freedBytes,key,params)=>{const value={id:cache.id,kind:"cache",state,bytes:sized.bytes,freedBytes,key,params:{name:cache.id,size:mib(sized.bytes),...params}};rows.push(value);say(value);};
  if(ports.isLink(path)){row("kept",0,"mesh.emergency-cache-link",{});continue;}
  const holders=open===null?null:emergencyHoldersV1(open,[path,ports.realpath(path)],ports.self),found=holders!==null&&holders.length===0?ports.newest(path,Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds),request.nowMs-policy.cacheAgeMilliseconds):{newestMs:0,partial:false};
  const verdict=reclaimVerdictV1({holders,partial:found.partial,newestMs:found.newestMs,nowMs:request.nowMs},policy.cacheAgeMilliseconds);
  if(verdict==="holders-unknown")row("kept",0,"mesh.emergency-holders-unknown",{});
  else if(verdict==="held")row("kept",0,"mesh.emergency-held",{holders:holders.map(holder=>`${holder} ${open.find(item=>item.pid===holder)?.command??""}`.trim()).join(", ")});
  else if(verdict==="timed-out")row("timed-out",0,"mesh.emergency-scan-timed-out",{});
  else if(verdict==="young")row("kept",0,"mesh.emergency-cache-young",{age:String(Math.floor((request.nowMs-found.newestMs)/60_000)),limit:String(age)});
  else if(request.dryRun===true)row("would-remove",0,"mesh.emergency-cache-would",{});
  else{const done=ports.empty(path,request.deadline,request.cancelled??(()=>false));bytes+=done.bytes;files+=done.files;if(done.done){ports.remove(path);row("removed",done.bytes,"mesh.emergency-cache-emptied",{size:mib(done.bytes),age});}else row("failed",done.bytes,"mesh.emergency-failed",{error:"not everything could be removed"});}
 }
 return {active:true,rows,bytes,files,...note===undefined?{}:{note}};
}

/** 🗄️ Removes the children of a replica folder (`lost`: rounds, `runs`: run records) that are older than `days` and that no process holds, oldest first, as one row for the folder; then the provisioning leftover of this machine (`setup` of the policy): the folder `<home>/semio-<origin>-setup` of the origin that `.cache/f/machine.json` names, only once the machine has joined, only as a real directory without a `.git`, and only when no process holds anything inside and nothing inside was written for `setup.days`. */
export function reclaimLeftoversV1(request,ports,say=()=>{}){
 const {policy,floorBytes}=request,rows=[],open=ports.open(),result={active:true,rows,bytes:0,files:0};
 if(ports.free()===null||ports.free()>=floorBytes)return {...result,active:false};
 for(const kind of typeof request.worktree==="string"?["lost","runs"]:[]){
  const rule=policy[kind],root=join(request.worktree,...rule.directory.split("/")),limit=rule.days*DAY;
  if(!ports.exists(root))continue;
  const children=ports.list(root).map(item=>({name:item.name,mtimeMs:ports.mtime(join(root,item.name))})).sort((left,right)=>left.mtimeMs-right.mtimeMs||(left.name<right.name?-1:1));
  let bytes=0,files=0,removed=0,kept=0,failed=0,first="";
  for(const child of children){
   if(request.cancelled?.()||Date.now()>=request.deadline||ports.free()>=request.targetBytes)break;
   const path=join(root,child.name);
   if(request.nowMs-child.mtimeMs<limit||ports.isLink(path)){kept++;continue;}
   const holders=open===null?null:emergencyHoldersV1(open,[path,ports.realpath(path)],ports.self);
   const found=holders!==null&&holders.length===0?ports.newest(path,Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds),request.nowMs-limit):{newestMs:0,partial:false};
   if(reclaimVerdictV1({holders,partial:found.partial,newestMs:found.newestMs,nowMs:request.nowMs},limit)!=="take"){kept++;continue;}
   if(request.dryRun===true){removed++;continue;}
   const done=ports.empty(path,request.deadline,request.cancelled??(()=>false));bytes+=done.bytes;files+=done.files;
   if(done.done&&ports.remove(path))removed++;else{failed++;if(first==="")first=child.name;}
  }
  if(removed+kept+failed===0)continue;
  const value={id:kind,kind,state:request.dryRun===true?"would-remove":removed>0?"removed":failed>0?"failed":"kept",bytes,freedBytes:bytes,key:"mesh.emergency-leftovers",params:{name:rule.directory,size:mib(bytes),removed:String(removed),kept:String(kept),days:String(rule.days),failed:failed===0?"":`; failed / fehlgeschlagen: ${failed} (${first})`}};
  rows.push(value);say(value);result.bytes+=bytes;result.files+=files;
 }
 const rule=policy.setup,machine=rule===undefined||typeof request.worktree!=="string"?null:ports.machine(request.worktree);
 if(rule!==undefined&&typeof machine?.origin==="string"&&new RegExp(rule.origin,"u").test(machine.origin)&&!request.cancelled?.()&&Date.now()<request.deadline&&ports.free()<request.targetBytes){
  const name=rule.name.replace("{origin}",machine.origin),path=join(request.home,name),limit=rule.days*DAY;
  if(ports.exists(path)&&!ports.isLink(path)){
   const sized=ports.size(path,Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds)),row=(state,freedBytes,key,params={})=>{const value={id:"setup",kind:"setup",state,bytes:sized.bytes,freedBytes,key,params:{name,size:mib(sized.bytes),days:String(rule.days),origin:machine.origin,...params}};rows.push(value);say(value);};
   const holders=open===null?null:emergencyHoldersV1(open,[path,ports.realpath(path)],ports.self),found=holders!==null&&holders.length===0?ports.newest(path,Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds),request.nowMs-limit):{newestMs:0,partial:false};
   const verdict=rule.keep.some(entry=>ports.exists(join(path,entry)))?"checkout":reclaimVerdictV1({holders,partial:found.partial,newestMs:found.newestMs,nowMs:request.nowMs},limit);
   if(verdict==="checkout")row("kept",0,"mesh.emergency-setup-checkout");
   else if(verdict==="holders-unknown")row("kept",0,"mesh.emergency-holders-unknown");
   else if(verdict==="held")row("kept",0,"mesh.emergency-held",{holders:holders.map(holder=>`${holder} ${open.find(item=>item.pid===holder)?.command??""}`.trim()).join(", ")});
   else if(verdict==="timed-out")row("timed-out",0,"mesh.emergency-scan-timed-out");
   else if(verdict==="young")row("kept",0,"mesh.emergency-setup-young",{age:String(Math.floor((request.nowMs-found.newestMs)/60_000)),limit:String(Math.floor(limit/60_000))});
   else if(request.dryRun===true)row("would-remove",0,"mesh.emergency-setup-would");
   else{const done=ports.empty(path,request.deadline,request.cancelled??(()=>false));result.bytes+=done.bytes;result.files+=done.files;if(done.done&&ports.remove(path))row("removed",done.bytes,"mesh.emergency-setup-removed",{size:mib(done.bytes)});else row("failed",done.bytes,"mesh.emergency-failed",{error:"not everything could be removed"});}
  }
 }
 return result;
}

/** 🦀️ Whether an entry of a Rust compiler partition folder goes: `take`, else why it stays (`link`, `young` by the write time of the entry itself, `leases-unknown`, `leased`, `holders-unknown`, `held`, `timed-out`, `young` by the newest write inside; see `reclaimVerdictV1`). */
export const reclaimRustVerdictV1=(input,idleMilliseconds)=>input.link?"link":input.nowMs-input.mtimeMs<idleMilliseconds?"young":input.leased===null?"leases-unknown":input.leased?"leased":reclaimVerdictV1(input,idleMilliseconds);

/** 🦀️ Removes, from the folders of the mounted Rust compiler partition that `policy.rustContents.trees` names (build sessions, target sessions and unit lanes below `.cache/b/r/m`), the children that nothing holds (no open file or working directory of a live process, no live lease below it) and nothing wrote for `idleMilliseconds`, oldest first, as one row per folder; the partition itself, its image and everything younger stay, so a retired worker that cannot compile gives back what an old build left. Cargo and the unit store rebuild every entry on demand.
 * @see ../../🧬️schema/🔣️.json `Policy.disk.emergency.rustContents` */
export function reclaimRustContentsV1(request,ports,say=()=>{}){
 const {policy,floorBytes}=request,rule=policy.rustContents,rows=[],result={active:true,rows,bytes:0,files:0};
 if(typeof request.worktree!=="string"||ports.free()===null||ports.free()>=floorBytes)return {...result,active:false};
 const base=join(request.worktree,policy.nativeRoot,...rule.partition,rule.mounted),minutes=String(Math.floor(rule.idleMilliseconds/60_000));
 if(!ports.exists(base))return {...result,active:false};
 const open=ports.open(),leases=emergencyLeasesV1(request.worktree,policy,ports,request.nowMs);
 for(const tree of rule.trees){
  const root=join(base,...tree.directory);
  if(!ports.exists(root)||ports.isLink(root))continue;
  const children=ports.list(root).map(item=>({name:item.name,mtimeMs:ports.mtime(join(root,item.name))})).sort((left,right)=>left.mtimeMs-right.mtimeMs||(left.name<right.name?-1:1));
  let bytes=0,files=0,removed=0,kept=0,failed=0,first="";
  for(const child of children){
   if(request.cancelled?.()||Date.now()>=request.deadline||ports.free()>=request.targetBytes)break;
   const path=join(root,child.name),names=[...new Set([path,ports.realpath(path)])];
   const holders=open===null?null:emergencyHoldersV1(open,names,ports.self,true),fact={link:ports.isLink(path),mtimeMs:child.mtimeMs,nowMs:request.nowMs,leased:leases===null?null:emergencyLeaseLiveV1(names,policy.leaseResourcePrefix,leases.held,leases.queued),holders,partial:false,newestMs:0};
   if(reclaimRustVerdictV1(fact,rule.idleMilliseconds)!=="take"){kept++;continue;}
   const found=ports.newest(path,Math.min(request.deadline,Date.now()+rule.scanMilliseconds),request.nowMs-rule.idleMilliseconds);
   if(reclaimRustVerdictV1({...fact,partial:found.partial,newestMs:found.newestMs},rule.idleMilliseconds)!=="take"){kept++;continue;}
   if(request.dryRun===true){removed++;continue;}
   const done=ports.empty(path,request.deadline,request.cancelled??(()=>false));bytes+=done.bytes;files+=done.files;
   if(done.done&&ports.remove(path))removed++;else{failed++;if(first==="")first=child.name;}
  }
  const dry=request.dryRun===true,value={id:tree.id,kind:"rust-contents",state:dry?"would-remove":removed>0?"removed":failed>0?"failed":"kept",bytes,freedBytes:bytes,key:dry?"mesh.emergency-rust-contents-would":"mesh.emergency-rust-contents",params:{name:join(policy.nativeRoot,...rule.partition,rule.mounted,...tree.directory),size:mib(bytes),removed:String(removed),kept:String(kept),minutes,left:"",failed:failed===0?"":`; failed / fehlgeschlagen: ${failed} (${first})`}};
  rows.push(value);result.bytes+=bytes;result.files+=files;
 }
 const left=rows.length===0?[]:ports.list(base).map(item=>({name:item.name,bytes:ports.size(join(base,item.name),Math.min(request.deadline,Date.now()+policy.sizeKeptMilliseconds)).bytes})).sort((a,b)=>b.bytes-a.bytes).slice(0,4).filter(item=>item.bytes>0).map(item=>`${item.name} ${mib(item.bytes)}`).join(", ");
 if(left!==""&&rows.length>0)rows.at(-1).params.left=`; left / übrig: ${left}`;
 for(const value of rows)say(value);
 return result;
}

/** ⚖️️ The verdict on the retired overlay volume: `absent` (no mount point and no image), `holders-unknown` (the open files or the mounts could not be read), `foreign` (a volume is mounted at the mount point without any identity mark of the overlay volume), `land-active` (the lock folder names a live process), `held` (a process holds a file or its working directory below the mount) or `take`. */
export const reclaimOverlayVerdictV1=input=>!input.present?"absent":input.mounted===null||input.holders===null?"holders-unknown":input.mounted&&!input.identified?"foreign":input.landLive?"land-active":input.mounted&&input.holders.length>0?"held":"take";

/** 👥️ The pids of the live processes that hold a file, a mapped file or their working directory at or below one of `roots`, sorted; a working directory counts because it makes `umount` fail. */
export const reclaimOverlayHoldersV1=(rows,roots,self=[])=>[...new Set(rows.filter(row=>!self.includes(row.pid)&&roots.some(root=>row.path===root||row.path.startsWith(root+"/"))).map(row=>row.pid))].sort((left,right)=>left-right);

/** 💽️ Retires the overlay volume `<home>/.lv` of the old overlay layout: when no process holds anything below it and no land session is live, unmounts it with plain `umount`, ends the disk image helper that still holds the backing image (SIGTERM, which it ignores while the device is attached, then SIGKILL after `graceMilliseconds`: the device goes with it, the detach without `hdiutil` or `diskutil`), and removes the images (`.lv.sparseimage`, a stale `.lv.asif`), the mount folder and the lock folder; the bases (`o`) and mirrors (`m-`) inside rebuild on demand and live as plain folders on the boot volume now. A holder keeps the volume and is named in the row. One row `overlay-volume`. */
export function reclaimOverlayVolumeV1(request,ports,say=()=>{}){
 const rule=request.policy.overlayVolume,rows=[],result={active:true,rows,bytes:0,files:0},mount=join(request.home,rule.directory),lock=join(request.home,rule.lock),names=rule.images.map(name=>join(request.home,name)),images=names.filter(image=>ports.exists(image));
 const row=(state,bytes,freedBytes,key,params)=>{const value={id:"overlay-volume",kind:"overlay-volume",state,bytes,freedBytes,key,params:{name:mount,size:mib(bytes),...params}};rows.push(value);say(value);return result;};
 if(request.platform!=="darwin")return {...result,active:false};
 const open=ports.open(),ghosts=open===null?[]:names.filter(name=>!ports.exists(name)&&open.some(item=>item.path===name&&rule.helpers.includes(item.command)));
 const present=ports.exists(mount)||images.length>0||ghosts.length>0;
 if(!present)return {...result,active:false};
 const bytes=images.reduce((sum,image)=>sum+ports.allocated(image),0),mounts=ports.mountsOf(),mounted=mounts===null?null:mounts.some(item=>item.path===mount||item.path===ports.realpath(mount));
 const holders=open===null?null:reclaimOverlayHoldersV1(open,[mount,ports.realpath(mount)],ports.self),pid=ports.exists(lock)?ports.lockPid(lock):0,verdict=reclaimOverlayVerdictV1({present,mounted,identified:mounted===true&&rule.identities.some(name=>ports.exists(join(mount,name))),holders,landLive:pid>0&&!ports.self.includes(pid)&&ports.alive(pid)});
 if(verdict==="holders-unknown")return row("kept",bytes,0,"mesh.emergency-holders-unknown",{});
 if(verdict==="foreign")return row("kept",bytes,0,"mesh.emergency-overlay-foreign",{});
 if(verdict==="land-active")return row("kept",bytes,0,"mesh.emergency-overlay-land",{pid:String(pid)});
 if(verdict==="held")return row("kept",bytes,0,"mesh.emergency-overlay-held",{holders:holders.map(holder=>`${holder} ${open.find(item=>item.pid===holder)?.command??""}`.trim()).join(", ")});
 if(request.dryRun===true)return row("would-remove",bytes,0,"mesh.emergency-overlay-would",{count:String(images.length)});
 if(mounted&&!ports.umount(mount)&&(ports.mountsOf()??[]).some(item=>item.path===mount||item.path===ports.realpath(mount)))return row("failed",bytes,0,"mesh.emergency-overlay-unmount-failed",{error:"umount refused"});
 ports.fresh();
 const after=ports.open();
 if(after===null)return row("kept",bytes,0,"mesh.emergency-holders-unknown",{});
 const ended=new Set();
 for(const image of [...images,...ghosts]){
  const holding=after.filter(item=>item.path===image&&!ports.self.includes(item.pid)),strangers=holding.filter(item=>!rule.helpers.includes(item.command));
  if(strangers.length>0)return row("kept",bytes,0,"mesh.emergency-overlay-image-held",{holders:[...new Set(strangers.map(item=>`${item.pid} ${item.command}`))].join(", ")});
  for(const helper of new Set(holding.map(item=>item.pid))){
   const stop=(name,milliseconds)=>{ports.signal(helper,name);const until=Date.now()+milliseconds;while(ports.alive(helper)&&Date.now()<until)ports.wait(100);return !ports.alive(helper);};
   if(!stop("SIGTERM",rule.graceMilliseconds)&&!stop("SIGKILL",rule.detachMilliseconds))return row("failed",bytes,0,"mesh.emergency-overlay-failed",{error:`process ${helper} still holds the image`});
   ended.add(helper);
  }
 }
 if(images.length===0&&ended.size===0)return {...result,active:false};
 let removed=0,failed="";
 for(const image of images){if(ports.isLink(image)){failed=failed||`${image} is a link`;continue;}try{ports.unlink(image);removed++;}catch(error){failed=failed||String(error?.code??error?.message);}}
 if(ports.exists(lock)){ports.empty(lock,request.deadline,request.cancelled??(()=>false));ports.remove(lock);}
 if(removed===images.length&&ports.exists(mount))ports.remove(mount);
 const freed=removed===images.length?bytes:0;
 result.bytes=freed;result.files=removed;
 if(failed!=="")return row("failed",bytes,freed,"mesh.emergency-overlay-failed",{error:failed});
 if(images.length===0)return row("removed",0,0,"mesh.emergency-overlay-detached",{holders:[...ended].join(", ")});
 return row("removed",bytes,freed,"mesh.emergency-overlay-removed",{count:String(removed),size:mib(bytes)});
}
