/** 🔭️ The bounded disk census of the account of this machine: the sizes of the children of the home directory and of `~/Library`, of the temporary folders of the user and of the system folders that `Policy.disk.census` of the mesh schema names, the local snapshots of the volume, the disk images found on the way (allocated bytes, never the capacity) and the split of the APFS container into the data volume and its sibling volumes (system, preboot, recovery, swap). A walk allocates blocks, never follows a link and never crosses a device. Work is incremental: every call spends at most `budgetMilliseconds` (`continuedBudgetMilliseconds` while a census is unfinished), in slices per folder that start at `firstSliceMilliseconds` and double every round up to `sliceMilliseconds`, keeps the open directories of an unfinished folder in `<mesh>/census.json`, stops at once when `<mesh>/collect.cancel` is touched, and closes a folder that has used `unitMilliseconds` of walking as `bounded` (a lower bound with the open directories named), so the census always ends (`partial` until then).
 * @see ../🧬️schema/🔣️.json `Policy.disk.census`
 * @see ./🧪️tests/🟦️.ts */
import {lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const blocks=info=>info.blocks===undefined?info.size:info.blocks*512;

/** 🏷️ The bilingual label of a folder: the schema label of its id (`group:relative path`), else the group label with the folder name. */
export const censusLabelV1=(policy,group,rel)=>{
 const known=policy.labels[`${group}:${rel}`],base=policy.groups[group];
 return known??{en:`${base.en}: ${rel.split("/").at(-1)}`,de:`${base.de}: ${rel.split("/").at(-1)}`};
};

/** 🧭️ The folders to size: the children of every group root (minus the skipped names) or the root itself, `{id,group,path,rel}`; `names(path)` lists a directory (`null` when unreadable). */
export const censusUnitsV1=(policy,bases,names)=>{
 const units=[];
 for(const root of policy.roots){
  const base=bases[root.base];if(base===undefined||base===null)continue;
  const path=join(base,...root.path),rel=[...root.path].join("/");
  if(root.children===true){for(const name of names(path)??[])if(!(root.skip??[]).includes(name))units.push({id:`${root.group}:${rel===""?"":rel+"/"}${name}`,group:root.group,path:join(path,name),rel:`${rel===""?"":rel+"/"}${name}`});}
  else units.push({id:`${root.group}:${rel}`,group:root.group,path,rel:root.base==="root"?`/${rel}`:rel});
 }
 return units;
};

/** 🔄️ Merges the folders of this call into the kept state: new folders start pending, vanished ones go, finished sizes stay. A state older than `refreshMilliseconds` and complete starts over. */
export const censusMergeV1=(policy,state,units,nowMs)=>{
 const kept=state!==undefined&&state!==null&&state.version===1&&typeof state.units==="object"?state:undefined;
 const finished=kept!==undefined&&Object.values(kept.units).every(row=>row.done);
 const fresh=kept===undefined||(finished&&nowMs-kept.startedMs>=policy.refreshMilliseconds);
 const base=fresh?{version:1,startedMs:nowMs,updatedMs:nowMs,units:{}}:kept;
 const out={};
 for(const unit of units)out[unit.id]=base.units[unit.id]??{group:unit.group,path:unit.path,rel:unit.rel,bytes:0,files:0,unreadable:0,walkedMs:0,images:[],done:false,stack:null,device:null};
 return {...base,units:out};
};

/** 🖼️ Keeps the `maximumImages` largest disk image files (by allocated bytes) a folder holds, `{path,bytes}`, so a sparse image that grew inside an unfinished tree is named before the tree is done. */
const censusImageV1=(policy,unit,path,bytes)=>{
 const rows=unit.images??=[];rows.push({path,bytes});rows.sort((left,right)=>right.bytes-left.bytes||(left.path<right.path?-1:1));rows.length=Math.min(rows.length,policy.maximumImages??8);
};

/** 🚶️ Advances one folder until `deadline` (or until `ports.cancelled`): pops directories off its open stack, counts allocated blocks of files and links (never entered), enters only directories of the same device and keeps at most `maximumPending` open directories in the kept stack; a directory that finds the stack full is walked at once from a local overflow list and, when the deadline ends that, handed to the stack, so no directory is ever left out of the sum. Files that end in one of `imageNames` are noted in `images`.
 * @see ../🧬️schema/🔣️.json `Policy.disk.census` */
export const censusWalkV1=(policy,unit,deadline,ports)=>{
 const began=ports.now(),names=policy.imageNames??[],spill=[];let visited=0;
 if(unit.stack===null){
  const info=ports.lstat(unit.path);
  if(info===null){unit.done=true;unit.unreadable++;return unit;}
  unit.device=info.dev;
  if(!info.isDirectory){unit.bytes+=info.blocks;unit.files++;unit.done=true;return unit;}
  unit.stack=[unit.path];
 }
 while(unit.stack.length>0||spill.length>0){
  if(ports.now()>=deadline||(++visited%64===0&&ports.cancelled?.()===true))break;
  const directory=spill.length>0?spill.pop():unit.stack.pop();ports.at?.(directory);const items=ports.list(directory);
  if(items===null){unit.unreadable++;continue;}
  for(const item of items){
   const path=join(directory,item.name),info=ports.lstat(path);
   if(info===null){unit.unreadable++;continue;}
   if(item.isDirectory&&!info.isLink){if(info.dev===unit.device)(unit.stack.length<policy.maximumPending?unit.stack:spill).push(path);}
   else{unit.bytes+=info.blocks;unit.files++;if(names.some(suffix=>item.name.endsWith(suffix)))censusImageV1(policy,unit,path,info.blocks);}
  }
 }
 unit.stack.push(...spill);unit.walkedMs=(unit.walkedMs??0)+Math.max(0,ports.now()-began);
 if(unit.stack.length===0){unit.done=true;unit.stack=null;}
 return unit;
};

/** ⛔️ Closes an unfinished folder that has walked `unitMilliseconds` as `bounded`: what it counted stays as a lower bound, `bounded` holds the number of directories left open, so one huge or fast changing tree can never keep the census partial for ever. */
export const censusBoundV1=(policy,unit)=>{
 if(unit.done||policy.unitMilliseconds===undefined||(unit.walkedMs??0)<policy.unitMilliseconds)return unit;
 unit.bounded=unit.stack?.length??0;unit.done=true;unit.stack=null;
 return unit;
};

/** ⏱️ Spends the budget in round robin over the pending folders, one slice each per round (short first, so small folders finish at once); `ports.save` keeps the state after every slice, so a call that is cut short still leaves its progress. */
export const censusStepV1=(policy,state,ports)=>{
 const end=ports.now()+policy.budgetMilliseconds;let round=0;
 for(;;){
  const pending=Object.entries(state.units).filter(([,unit])=>!unit.done);
  if(pending.length===0||ports.now()>=end||ports.cancelled?.()===true)break;
  const slice=Math.min(policy.sliceMilliseconds,policy.firstSliceMilliseconds*2**round++);
  for(const [id,unit] of pending){const left=end-ports.now();if(left<=0||ports.cancelled?.()===true)break;state.current=id;ports.save?.(state);censusBoundV1(policy,censusWalkV1(policy,unit,ports.now()+Math.min(slice,left),ports));state.updatedMs=ports.now();ports.save?.(state);}
 }
 state.updatedMs=ports.now();
 return state;
};

/** 🧮️ The split of an APFS container out of `diskutil info -plist` of the data volume (as JSON): the container size and free bytes, the bytes the data volume uses and `siblingBytes`, what the other volumes of the container hold (the sealed system volume, preboot, recovery and virtual memory), which no folder walk can ever find. `null` when a size is missing.
 * @see ../🧬️schema/🔣️.json `Census.volume` */
export const censusVolumeV1=info=>{
 const size=info?.APFSContainerSize,free=info?.APFSContainerFree,data=info?.CapacityInUse;
 if(![size,free,data].every(value=>Number.isFinite(value)&&value>=0))return null;
 return {containerBytes:size,containerFreeBytes:free,dataBytes:data,siblingBytes:Math.max(0,size-free-data)};
};

/** 📋️ The rows of the report, largest first (at most `maximumRows`), and the totals: `complete` once every folder is finished or bounded, `accountedBytes` the sum of all folders, `unaccountedBytes` what the volume uses beyond them (`null` without a used size). With a `volume` (`censusVolumeV1`) the unaccounted bytes are split into `siblingBytes` (other volumes of the container) and `unwalkedBytes` (data volume bytes outside every folder, or still pending); `progress` counts finished folders, files and open directories, `images` names the largest disk image files (allocated bytes) of all folders.
 * @see ../🧬️schema/🔣️.json `Census` */
export const censusReportV1=(policy,state,usedBytes,volume)=>{
 const rows=Object.entries(state.units).map(([id,unit])=>({id,group:unit.group,path:unit.path,rel:unit.rel,bytes:unit.bytes,files:unit.files,state:unit.done?(unit.blocked!==undefined?"blocked":unit.bounded!==undefined?"bounded":unit.unreadable>0?"unreadable":"done"):"partial",unreadable:unit.unreadable,...unit.blocked===undefined?{}:{blocked:unit.blocked},...unit.bounded===undefined?{}:{open:unit.bounded},label:censusLabelV1(policy,unit.group,unit.rel)})).sort((left,right)=>right.bytes-left.bytes||(left.id<right.id?-1:1));
 const accounted=rows.reduce((sum,row)=>sum+row.bytes,0),pending=rows.filter(row=>row.state==="partial").length,units=Object.values(state.units);
 const groups=Object.keys(policy.groups).map(group=>({group,bytes:rows.filter(row=>row.group===group).reduce((sum,row)=>sum+row.bytes,0),...policy.groups[group]})).sort((left,right)=>right.bytes-left.bytes);
 const images=Object.entries(state.units).flatMap(([id,unit])=>(unit.images??[]).map(image=>({path:image.path,bytes:image.bytes,unit:id}))).sort((left,right)=>right.bytes-left.bytes||(left.path<right.path?-1:1)).slice(0,policy.maximumRows);
 const unaccounted=usedBytes===null||usedBytes===undefined?null:Math.max(0,usedBytes-accounted);
 return {complete:pending===0,partial:pending>0,pending,count:rows.length,startedMs:state.startedMs,updatedMs:state.updatedMs,usedBytes:usedBytes??null,accountedBytes:accounted,unaccountedBytes:unaccounted,...volume===undefined||volume===null?{}:{volume:{...volume,unwalkedBytes:Math.max(0,volume.dataBytes-accounted)}},progress:{finished:rows.length-pending,total:rows.length,files:units.reduce((sum,unit)=>sum+unit.files,0),open:units.reduce((sum,unit)=>sum+(unit.stack?.length??0),0),walkedMs:units.reduce((sum,unit)=>sum+(unit.walkedMs??0),0)},images,imageBytes:images.reduce((sum,image)=>sum+image.bytes,0),groups,rows:rows.slice(0,policy.maximumRows)};
};

/** 📸️ The dates of a `tmutil listlocalsnapshotdates` listing (`YYYY-MM-DD-HHMMSS`), oldest first. */
export const censusSnapshotDatesV1=text=>text.split("\n").map(line=>line.trim()).filter(line=>/^\d{4}-\d{2}-\d{2}-\d{6}$/u.test(line)).sort();

/** 🧱️ The base folders: the home directory; the per-user system folder of macOS (`getconf DARWIN_USER_DIR`, its parent holds `T`, `C` and `0`) and the system root, both only for the real environment of the process (a substituted environment, as in a test, names neither). */
export const censusBasesV1=environment=>{
 const real=environment===process.env,user=real&&process.platform==="darwin"?spawnSync("getconf",["DARWIN_USER_DIR"],{encoding:"utf8",timeout:3000}).stdout?.trim().replace(/[\\/]+$/u,""):undefined;
 return {home:environment.HOME??environment.USERPROFILE??homedir(),temporary:user===undefined||user===""?null:dirname(user),root:real&&process.platform!=="win32"?"/":null};
};

/** 🔌️ The real ports of this machine. */
export const censusPortsV1=(policy,environment=process.env)=>({
 now:()=>Date.now(),
 lstat:path=>{try{const info=lstatSync(path);return {dev:info.dev,blocks:blocks(info),isDirectory:info.isDirectory(),isLink:info.isSymbolicLink()};}catch{return null;}},
 list:path=>{try{return readdirSync(path,{withFileTypes:true}).map(item=>({name:item.name,isDirectory:item.isDirectory()}));}catch{return null;}},
 snapshots:()=>{
  if(process.platform!=="darwin")return {state:"unavailable",dates:[]};
  const ran=spawnSync(policy.snapshots.command,["listlocalsnapshotdates",policy.snapshots.mount],{encoding:"utf8",timeout:policy.snapshotMilliseconds,windowsHide:true});
  return ran.status===0?{state:"ok",dates:censusSnapshotDatesV1(String(ran.stdout))}:{state:"failed",dates:[]};
 },
 volume:()=>{
  if(process.platform!=="darwin"||policy.volume===undefined)return null;
  const info=spawnSync("diskutil",["info","-plist",policy.volume.mount],{encoding:"utf8",timeout:policy.volume.milliseconds,windowsHide:true});
  if(info.status!==0)return null;
  const json=spawnSync("plutil",["-convert","json","-o","-","-"],{input:String(info.stdout),encoding:"utf8",timeout:policy.volume.milliseconds,windowsHide:true});
  try{return json.status===0?censusVolumeV1(JSON.parse(String(json.stdout))):null;}catch{return null;}
 },
 bases:censusBasesV1(environment),
 walk:(directory,policy,bases,file)=>censusSpawnV1(directory,policy,bases,file),
 read:file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}},
 write:(file,value)=>{try{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,file);}catch{}}
});

/** 🧒️ The walk of one call, run in a child process (`walk`): the folders, the merge and the budgeted step with the state saved after every slice, `current` naming the folder in progress and `<mesh>/census.at` the directory in progress (throttled). A directory that blocks for ever (a protected folder that waits for a permission prompt nobody can answer) can only be left by killing this process, which the caller does at the end of the budget. */
export function censusChildV1(input){
 const {policy,bases,file,directory}=input,ports=censusPortsV1(policy);let last=0;
 const began=Date.now(),cancelFile=join(directory,"collect.cancel"),cancelled=()=>{try{return statSync(cancelFile).mtimeMs>=began;}catch{return false;}};
 const at=where=>{const now=Date.now();if(now-last>=250){last=now;ports.write(join(directory,"census.at"),{where,atMs:now});}};
 const units=censusUnitsV1(policy,bases,path=>ports.list(path)?.map(item=>item.name)??null),state=censusMergeV1(policy,ports.read(file),units,ports.now());
 const walking={...ports,at,cancelled,list:path=>{at(path);return ports.list(path);},save:value=>ports.write(file,value)};
 censusStepV1(policy,state,walking);
 delete state.current;ports.write(file,state);
}

/** ⏱️ Runs the child that walks, killing it after the budget and a grace time: `{killed}`. */
const censusSpawnV1=(directory,policy,bases,file)=>{
 const ran=spawnSync(process.execPath,[fileURLToPath(import.meta.url),"walk"],{input:JSON.stringify({policy,bases,file,directory}),encoding:"utf8",timeout:policy.budgetMilliseconds+policy.graceMilliseconds,killSignal:"SIGKILL",windowsHide:true});
 return {killed:ran.error!==undefined||ran.signal!==null};
};

/** 🪤️ Marks the folder that was in progress when the child was killed as blocked (finished with what it had, named by the directory it stuck in), so the next call goes on after it. */
export const censusBlockedV1=(state,where)=>{
 const unit=state?.current===undefined?undefined:state.units[state.current];
 if(unit===undefined||unit.done)return state;
 unit.done=true;unit.stack=null;unit.blocked=where??unit.path;unit.unreadable++;
 delete state.current;
 return state;
};

/** 🔭️ Runs one incremental pass: the child walks within the budget (`continuedBudgetMilliseconds` when a kept census is still unfinished) and saves its progress, the state is read back, a folder in which the child had to be killed is marked blocked, and the report is answered with the local snapshots and the split of the APFS container. With `walk` false it only reads the state (`undefined` without one). */
export function censusRunV1(directory,policy,ports,usedBytes,walk=true){
 const file=join(directory,policy.stateFile),volume=ports.volume?.()??null;
 if(!walk){const held=ports.read(file);return held===undefined||held===null||held.version!==1?undefined:censusReportV1(policy,held,usedBytes,volume);}
 const kept=ports.read(file),unfinished=kept!==undefined&&kept!==null&&kept.version===1&&typeof kept.units==="object"&&Object.values(kept.units).some(row=>!row.done),effective=unfinished&&policy.continuedBudgetMilliseconds!==undefined?{...policy,budgetMilliseconds:policy.continuedBudgetMilliseconds}:policy;
 const outcome=ports.walk(directory,effective,ports.bases,file);
 let state=ports.read(file);
 if(state===undefined||state===null)return undefined;
 if(outcome.killed){state=censusBlockedV1(state,ports.read(join(directory,"census.at"))?.where);ports.write(file,state);}
 return {...censusReportV1(policy,state,usedBytes,volume),snapshots:ports.snapshots()};
}

if(process.argv[1]!==undefined&&process.argv[2]==="walk"&&import.meta.url===pathToFileURL(process.argv[1]).href){
 censusChildV1(JSON.parse(readFileSync(0,"utf8")));
}
