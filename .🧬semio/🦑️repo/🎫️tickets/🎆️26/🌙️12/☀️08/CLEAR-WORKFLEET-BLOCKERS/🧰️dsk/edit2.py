M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/"
def sub(path,pairs):
    s=open(path,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(a[:70],s.count(a))
        s=s.replace(a,b)
    open(path,"w",encoding="utf8").write(s)
sub(M+"🟨️.mjs",[
 ("else try{const info=lstatSync(path);bytes+=info.blocks===undefined?info.size:info.blocks*512;files++;}catch{}\n  }\n }\n return {bytes,files,partial};",
  "else if(!skip.includes(path))try{const info=lstatSync(path);bytes+=info.blocks===undefined?info.size:info.blocks*512;files++;}catch{}\n  }\n }\n return {bytes,files,partial};"),
 ("the paths of `skip` are not entered,","the paths of `skip` (directories and files) are not entered,"),
 ('{name:"worktree-cache",tier:null,mode:"census",roots:typeof worktree==="string"?[join(worktree,".cache")]:[]},',
  '{name:"worktree-cache",tier:6,mode:"ledger",roots:typeof worktree==="string"?[join(worktree,".cache")]:[],skip:[...images,...state===null?[]:[state]],worktree},'),
 ("(`DiskCategory` of the schema), cheapest to rebuild first:","(`DiskCategory` of the schema), cheapest to rebuild first (the build images, tier 5, and the ledger trees of the worktree cache, tier 6, last):"),
 ("while the free space is below `imageFloorBytes` and the collect floor is not reached:","while the free space is below the reclaim trigger (`meshReclaimV1`: the floor plus `reclaimTriggerMarginBytes`) and until it is back at the reclaim target (the floor plus `reclaimTargetMarginBytes`):"),
 (" if(free()>=policy.imageFloorBytes)return rows;"," const {trigger,target}=meshReclaimV1(floorBytes);\n if(free()>=trigger)return rows;"),
 ("  if(free()>=floorBytes)break;\n  const size=gib(row.bytes)","  if(free()>=target)break;\n  const size=gib(row.bytes)"),
 ("floor:gib(policy.imageFloorBytes)})});","floor:gib(trigger)})});"),
 ("const meshRemoveV1=(path,deadline)=>",
 '''/** 🎯️ The one derivation of the reclaim thresholds from the hard floor of the gate (`disk.floorBytes`, or the floor a caller asks for): images and ledger trees are collected whenever the free space is below `trigger` (floor plus `reclaimTriggerMarginBytes`) and until it is back at `target` (floor plus `reclaimTargetMarginBytes`), so no second floor can sit below the gate floor and leave a worker stuck under it. */
export function meshReclaimV1(floorBytes=meshPolicyV1.disk.floorBytes,policy=meshPolicyV1.disk){return {trigger:floorBytes+policy.reclaimTriggerMarginBytes,target:floorBytes+policy.reclaimTargetMarginBytes};}

/** 🗃️ The collectable trees of the worktree cache, read from the cache ledger of the worktree (`cacheLedger`, the policy `repo cache gc` sweeps by): the `native` areas of kind `tree` that declare a `collect` rule with an age and a `quiet` or `pid` custody (a `lease` or `sqlite` custody cannot be proven unheld from here and is never touched); a partition, a control area (`b`, `f`) or a path that leaves the cache is never listed. */
export function meshLedgerTreesV1(worktree,ledger=meshPolicyV1.disk.cacheLedger){
 const policy=readJson(join(worktree,...ledger)),root=policy?.roots?.native?.directory;
 if(typeof root!=="string"||!Array.isArray(policy.areas))return [];
 return policy.areas.filter(area=>area.root==="native"&&area.kind==="tree"&&typeof area.directory==="string"&&area.collect!==undefined&&["quiet","pid"].includes(area.collect.custody)&&typeof area.collect.unusedAgeMs==="number"&&!["b","f"].includes(area.directory.split("/")[0])&&!area.directory.split("/").some(part=>part===""||part===".."||part===".")).map(area=>({id:area.id,directory:join(worktree,root,...area.directory.split("/")),...area.collect}));
}

const meshPidAliveV1=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}};

const meshTouchedSinceV1=(path,cutoffMs,deadline)=>{
 const stack=[path];
 while(stack.length>0){
  if(Date.now()>=deadline)return true;
  const current=stack.pop();let info;try{info=lstatSync(current);}catch{continue;}
  if(info.mtimeMs>cutoffMs)return true;
  if(info.isDirectory())try{for(const item of readdirSync(current))stack.push(join(current,item));}catch{return true;}
 }
 return false;
};

/** 🗂️ Removes, from the ledger trees of the worktree cache (`meshLedgerTreesV1`), the entries that nothing holds and the cache rebuilds: an entry goes only when nothing inside it was written within the declared unused age and quiet time, its owner process is dead for a `pid` custody (an entry whose name carries no pid is kept), and it is no mounted volume or holds none for a `mounts` guard. Stops between entries when `cancelled()` says so or the deadline is passed; every removal is appended to `<mesh>/collect.jsonl`. */
export function meshCollectLedgerV1(directory,worktree,nowMs,deadline,ports,cancelled){
 const log=join(directory,"collect.jsonl"),alive=ports.alive??meshPidAliveV1;let bytes=0,files=0,note;
 for(const area of meshLedgerTreesV1(worktree)){
  let items=[];try{items=readdirSync(area.directory,{withFileTypes:true});}catch{continue;}
  const pattern=area.custody==="pid"?new RegExp(area.units??"^(?<pid>[0-9]+)-","u"):undefined,cutoff=nowMs-Math.max(area.unusedAgeMs,area.quietMs);
  for(const item of items){
   if(cancelled())return {bytes,files,note:"cancelled"};
   if(Date.now()>=deadline)return {bytes,files,note:"timed out"};
   const path=join(area.directory,item.name);
   if(pattern!==undefined){const pid=Number(pattern.exec(item.name)?.groups?.pid);if(!Number.isSafeInteger(pid)||pid<=0||alive(pid))continue;}
   if(area.guard==="mounts"&&(ports.mounted(path)||(ports.nested?.(path)??[]).length>0))continue;
   if(meshTouchedSinceV1(path,cutoff,deadline))continue;
   const row=meshRemoveV1(path,deadline);bytes+=row.bytes;files+=row.files;
   appendLine(log,{atMs:Date.now(),name:area.id,state:"ledger-removed",path:item.name,bytes:row.bytes});
  }
 }
 return {bytes,files,note};
}

const meshRemoveV1=(path,deadline)=>'''),
 ("tier 4 stale build views older than `viewDays`. It reports","tier 4 stale build views older than `viewDays`; tier 5 build images and tier 6 ledger trees of the worktree cache only while the free space is below the reclaim trigger (`meshReclaimV1`), until it is back at the target above the floor. Progress goes to `<mesh>/collect.jsonl` per step and a cancel (`<mesh>/collect.cancel` newer than the run) ends the run between steps and entries. It reports"),
 ("const policy=meshPolicyV1.disk,steps=[],ports={...meshImagePortsV1(policy,environment),...imagePorts},before=ports.free(),started=Date.now(),stop=started+policy.collectMilliseconds,deadline=()=>Math.min(stop,Date.now()+policy.removeMilliseconds);\n const reached=()=>{const free=ports.free();return free!==null&&free>=floorBytes;};",
  "const policy=meshPolicyV1.disk,steps=[],started=Date.now(),stop=started+policy.collectMilliseconds,deadline=()=>Math.min(stop,Date.now()+policy.removeMilliseconds),base={...meshImagePortsV1(policy,environment),...imagePorts};\n const ports={...base,cancelled:base.cancelled??(()=>{try{return statSync(join(directory,\"collect.cancel\")).mtimeMs>=started;}catch{return false;}})},before=ports.free(),{trigger,target}=meshReclaimV1(floorBytes,policy),log=join(directory,\"collect.jsonl\");\n const reached=()=>{const free=ports.free();return free!==null&&free>=floorBytes;},satisfied=()=>{const free=ports.free();return free!==null&&free>=target;};\n let stopped=false;"),
 ("  if(reached()||Date.now()>=stop)break;\n  let bytes=0","  if(satisfied()||Date.now()>=stop)break;\n  if(ports.cancelled()){stopped=true;break;}\n  let bytes=0"),
 ('   if(rows.some(row=>row.state==="timed-out"))note="timed out";\n',
  '   if(rows.some(row=>row.state==="timed-out"))note="timed out";\n   if(rows.some(row=>row.state==="cancelled"))stopped=true;\n  }else if(category.mode==="ledger"){\n   if(ports.free()===null||ports.free()>=trigger)continue;\n   const row=meshCollectLedgerV1(directory,category.worktree,nowMs,stop,ports,ports.cancelled);bytes+=row.bytes;files+=row.files;note=row.note;if(note==="cancelled")stopped=true;\n'),
 ("  steps.push({tier:category.tier,name:category.name,bytes,files,...note===undefined?{}:{note}});\n }",
  "  steps.push({tier:category.tier,name:category.name,bytes,files,...note===undefined?{}:{note}});\n  appendLine(log,{atMs:Date.now(),name:category.name,state:\"step\",bytes,files,freeBytes:ports.free()});\n  if(stopped)break;\n }"),
 ('row.tier===5?(before!==null&&before>=policy.imageFloorBytes?"above-image-floor":"image-held"):row.tier===1||row.tier===4?"not-aged"',
  'row.tier===5?(before!==null&&before>=trigger?"above-reclaim-trigger":"image-held"):row.tier===1||row.tier===4||row.tier===6?"not-aged"'),
 ("reached:done,steps,remaining,blocked,images};","reached:done,...stopped?{cancelled:true}:{},steps,remaining,blocked,images};"),
])
