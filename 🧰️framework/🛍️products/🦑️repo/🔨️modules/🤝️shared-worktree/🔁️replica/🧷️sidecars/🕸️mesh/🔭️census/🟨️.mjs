/** 🔭️ The bounded disk census of the account of this machine: the sizes of the children of the home directory and of `~/Library`, of the temporary folders of the user and of the system folders that `Policy.disk.census` of the mesh schema names, plus the local snapshots of the volume. A walk allocates blocks, never follows a link and never crosses a device. Work is incremental: every call spends at most `budgetMilliseconds`, in slices per folder that start at `firstSliceMilliseconds` and double every round up to `sliceMilliseconds`, and keeps the open directories of an unfinished folder in `<mesh>/census.json`, so repeated calls finish the census (`partial` until then).
 * @see ../🧬️schema/🔣️.json `Policy.disk.census`
 * @see ./🧪️tests/🟦️.ts */
import {lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync} from "node:fs";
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
 for(const unit of units)out[unit.id]=base.units[unit.id]??{group:unit.group,path:unit.path,rel:unit.rel,bytes:0,files:0,unreadable:0,dropped:0,done:false,stack:null,device:null};
 return {...base,units:out};
};

/** 🚶️ Advances one folder until `deadline`: pops directories off its open stack, counts allocated blocks of files and links (never entered), enters only directories of the same device, keeps at most `maximumPending` open directories (the rest is counted in `dropped`). */
export const censusWalkV1=(policy,unit,deadline,ports)=>{
 if(unit.stack===null){
  const info=ports.lstat(unit.path);
  if(info===null){unit.done=true;unit.unreadable++;return unit;}
  unit.device=info.dev;
  if(!info.isDirectory){unit.bytes+=info.blocks;unit.files++;unit.done=true;return unit;}
  unit.stack=[unit.path];
 }
 while(unit.stack.length>0){
  if(ports.now()>=deadline)break;
  const directory=unit.stack.pop();ports.at?.(directory);const items=ports.list(directory);
  if(items===null){unit.unreadable++;continue;}
  for(const item of items){
   const path=join(directory,item.name),info=ports.lstat(path);
   if(info===null){unit.unreadable++;continue;}
   if(item.isDirectory&&!info.isLink){if(info.dev===unit.device){if(unit.stack.length<policy.maximumPending)unit.stack.push(path);else unit.dropped++;}}
   else{unit.bytes+=info.blocks;unit.files++;}
  }
 }
 if(unit.stack.length===0){unit.done=true;unit.stack=null;}
 return unit;
};

/** ⏱️ Spends the budget in round robin over the pending folders, one slice each per round (short first, so small folders finish at once); `ports.save` keeps the state after every slice, so a call that is cut short still leaves its progress. */
export const censusStepV1=(policy,state,ports)=>{
 const end=ports.now()+policy.budgetMilliseconds;let round=0;
 for(;;){
  const pending=Object.entries(state.units).filter(([,unit])=>!unit.done);
  if(pending.length===0||ports.now()>=end)break;
  const slice=Math.min(policy.sliceMilliseconds,policy.firstSliceMilliseconds*2**round++);
  for(const [id,unit] of pending){const left=end-ports.now();if(left<=0)break;state.current=id;ports.save?.(state);censusWalkV1(policy,unit,ports.now()+Math.min(slice,left),ports);state.updatedMs=ports.now();ports.save?.(state);}
 }
 state.updatedMs=ports.now();
 return state;
};

/** 📋️ The rows of the report, largest first (at most `maximumRows`), and the totals: `complete` once every folder is finished, `accountedBytes` the sum of all folders, `unaccountedBytes` what the volume uses beyond them (`null` without a used size). */
export const censusReportV1=(policy,state,usedBytes)=>{
 const rows=Object.entries(state.units).map(([id,unit])=>({id,group:unit.group,path:unit.path,rel:unit.rel,bytes:unit.bytes,files:unit.files,state:unit.done?(unit.blocked!==undefined?"blocked":unit.unreadable>0?"unreadable":"done"):"partial",unreadable:unit.unreadable,...unit.blocked===undefined?{}:{blocked:unit.blocked},label:censusLabelV1(policy,unit.group,unit.rel)})).sort((left,right)=>right.bytes-left.bytes||(left.id<right.id?-1:1));
 const accounted=rows.reduce((sum,row)=>sum+row.bytes,0),pending=rows.filter(row=>row.state==="partial").length;
 const groups=Object.keys(policy.groups).map(group=>({group,bytes:rows.filter(row=>row.group===group).reduce((sum,row)=>sum+row.bytes,0),...policy.groups[group]})).sort((left,right)=>right.bytes-left.bytes);
 return {complete:pending===0,partial:pending>0,pending,count:rows.length,startedMs:state.startedMs,updatedMs:state.updatedMs,usedBytes:usedBytes??null,accountedBytes:accounted,unaccountedBytes:usedBytes===null||usedBytes===undefined?null:Math.max(0,usedBytes-accounted),groups,rows:rows.slice(0,policy.maximumRows)};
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
 bases:censusBasesV1(environment),
 walk:(directory,policy,bases,file)=>censusSpawnV1(directory,policy,bases,file),
 read:file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}},
 write:(file,value)=>{try{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,file);}catch{}}
});

/** 🧒️ The walk of one call, run in a child process (`walk`): the folders, the merge and the budgeted step with the state saved after every slice, `current` naming the folder in progress and `<mesh>/census.at` the directory in progress (throttled). A directory that blocks for ever (a protected folder that waits for a permission prompt nobody can answer) can only be left by killing this process, which the caller does at the end of the budget. */
export function censusChildV1(input){
 const {policy,bases,file,directory}=input,ports=censusPortsV1(policy);let last=0;
 const at=where=>{const now=Date.now();if(now-last>=250){last=now;ports.write(join(directory,"census.at"),{where,atMs:now});}};
 const units=censusUnitsV1(policy,bases,path=>ports.list(path)?.map(item=>item.name)??null),state=censusMergeV1(policy,ports.read(file),units,ports.now());
 const walking={...ports,at,list:path=>{at(path);return ports.list(path);},save:value=>ports.write(file,value)};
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

/** 🔭️ Runs one incremental pass: the child walks within the budget and saves its progress, the state is read back, a folder in which the child had to be killed is marked blocked, and the report is answered with the local snapshots. With `walk` false it only reads the state (`undefined` without one). */
export function censusRunV1(directory,policy,ports,usedBytes,walk=true){
 const file=join(directory,policy.stateFile);
 if(!walk){const held=ports.read(file);return held===undefined||held===null||held.version!==1?undefined:censusReportV1(policy,held,usedBytes);}
 const outcome=ports.walk(directory,policy,ports.bases,file);
 let state=ports.read(file);
 if(state===undefined||state===null)return undefined;
 if(outcome.killed){state=censusBlockedV1(state,ports.read(join(directory,"census.at"))?.where);ports.write(file,state);}
 return {...censusReportV1(policy,state,usedBytes),snapshots:ports.snapshots()};
}

if(process.argv[1]!==undefined&&process.argv[2]==="walk"&&import.meta.url===pathToFileURL(process.argv[1]).href){
 censusChildV1(JSON.parse(readFileSync(0,"utf8")));
}
