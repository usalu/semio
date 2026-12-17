import {spawn} from "node:child_process";
import {realpathSync,statfsSync,lstatSync,readFileSync,readdirSync,statSync,writeFileSync,mkdirSync} from "node:fs";
import {homedir} from "node:os";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {Worker,isMainThread,parentPort,workerData} from "node:worker_threads";
import {meshCollectV1,meshDirectoryV1,meshDiskCensusV1,meshDiskPlanV1,meshEntryDirectoryV1,meshPlatformV1,meshPolicyV1,meshTreeSizeV1} from "../../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {buildOutputsCollectV1,buildOutputsDiscoverV1,buildOutputsPortsV1,buildOutputsSizeV1} from "../../🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs";

const POLICY=["🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","⚡️caching","💾️storage","🔒️enforcement","📦️budget","🔣️policy.json"];
const PLUGINS=["✏️s","🔌️plugins"];
const UNITS={B:1,KiB:1024,MiB:1048576,GiB:1073741824,TiB:1099511627776};

const notice=(en,de)=>({en,de});
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
const volumeFree=environment=>{try{const row=statfsSync(environment.HOME??environment.USERPROFILE??homedir());return row.bavail*row.bsize;}catch{return null;}};
const delta=(before,after)=>before===null||after===null?null:after-before;
const gib=bytes=>bytes>=2**30?`${Math.round(bytes/2**30*100)/100} GiB`:`${Math.round(bytes/2**20*10)/10} MiB`;
const sizeOf=(amount,unit)=>Math.round(Number(amount)*UNITS[unit]);
const aborted=signal=>signal?.aborted===true;
const resolveTarget=target=>typeof target==="string"?storageTargetsV1.find(row=>row.id===target):storageTargetsV1.find(row=>row.id===target?.id);

/** 🗂️ How each disk category of the census belongs to the repository: its kind, the clear target that frees it and the categories inside it that are counted on their own (subtracted, so no byte is counted twice). `os-swap` and the reclaim tiers 8 to 11 are not the repository and stay out. */
export const storageCategoriesV1=Object.freeze({
 "user-cache":{kind:"cache",clearable:null,label:notice("User cache folder","Cache-Ordner des Benutzers")},
 "retained-births":{kind:"cache",clearable:"retained-births",label:notice("Retained build births","Aufbewahrte Build-Geburten")},
 "build-images":{kind:"cache",clearable:"build-images",label:notice("Build images","Build-Images")},
 "launcher-caches":{kind:"cache",clearable:null,minus:["rebuildable-caches"],label:notice("Launcher caches","Launcher-Caches")},
 "rebuildable-caches":{kind:"cache",clearable:"rebuildable-caches",label:notice("Rebuildable caches","Wiederherstellbare Caches")},
 "worktree-cache":{kind:"cache",clearable:"worktree-cache",label:notice("Worktree package and build caches","Paket- und Build-Caches des Arbeitsbaums")},
 "build-outputs":{kind:"cache",clearable:"build-outputs",label:notice("Build outputs","Build-Ausgaben")},
 "build-views":{kind:"cache",clearable:"build-views",label:notice("Build views","Build-Ansichten")},
 "entry-code":{kind:"cache",clearable:"entry-code",label:notice("Old adopted code seals","Alte übernommene Code-Siegel")},
 "run-logs":{kind:"cache",clearable:"run-logs",label:notice("Run logs and temporary files","Lauf-Protokolle und temporäre Dateien")},
 "install-generations":{kind:"cache",clearable:null,label:notice("Installed tool generations","Installierte Werkzeug-Generationen")},
 "worktree-source":{kind:"source",clearable:null,label:notice("Source files of the worktree","Quelldateien des Arbeitsbaums")},
 "replica-state":{kind:"state",clearable:null,minus:["run-logs"],label:notice("Replica state","Replica-Zustand")},
 "user-data":{kind:"state",clearable:null,minus:["install-generations"],label:notice("User data of semio","Benutzerdaten von semio")},
 "entry":{kind:"state",clearable:null,minus:["entry-code"],label:notice("Boot entry","Boot-Eintrag")}
});

/** 🎯️ The closed catalogue of clear targets: what each removes and by which existing mechanism (`mesh-collect` runs one category of the disk collector of the mesh, `cache-gc` runs `repo cache gc`). Source files and state are never targets. Plugin dependencies have no target of their own: a dependency generation is keyed by the lock content of a dependency owner, and the repo proves unused only the generations that no pointer, retained rollback, hold, consumer binding or live process names, so that is what `dependency-generations` clears. */
export const storageTargetsV1=Object.freeze([
 {id:"run-logs",label:notice("Run logs","Lauf-Protokolle"),description:notice("Run logs, task logs and temporary files older than a day","Lauf-Protokolle, Task-Protokolle und temporäre Dateien, die älter als ein Tag sind"),mechanism:{kind:"mesh-collect",category:"run-logs"}},
 {id:"entry-code",label:notice("Old code seals","Alte Code-Siegel"),description:notice("Adopted code seals except the newest two and the one the boot state uses","Übernommene Code-Siegel außer den zwei neuesten und dem vom Boot-Zustand genutzten"),mechanism:{kind:"mesh-collect",category:"entry-code"}},
 {id:"rebuildable-caches",label:notice("Rebuildable caches","Wiederherstellbare Caches"),description:notice("Files older than a week in the rebuildable folders of the launcher cache","Dateien, die älter als eine Woche sind, in den wiederherstellbaren Ordnern des Launcher-Caches"),mechanism:{kind:"mesh-collect",category:"rebuildable-caches"}},
 {id:"build-views",label:notice("Build views","Build-Ansichten"),description:notice("Stale build views older than a week","Veraltete Build-Ansichten, die älter als eine Woche sind"),mechanism:{kind:"mesh-collect",category:"build-views"}},
 {id:"retained-births",label:notice("Retained build births","Aufbewahrte Build-Geburten"),description:notice("Old retained build births of the worktree cache that nothing holds","Alte aufbewahrte Build-Geburten des Arbeitsbaum-Caches, die nichts hält"),mechanism:{kind:"mesh-collect",category:"retained-births"}},
 {id:"build-images",label:notice("Build images","Build-Images"),description:notice("Build images that are quiet, unmounted-able and open nowhere; they are rebuilt or fetched again","Build-Images, die ruhig und nirgends geöffnet sind und sich lösen lassen; sie werden neu gebaut oder geladen"),mechanism:{kind:"mesh-collect",category:"build-images"}},
 {id:"worktree-cache",label:notice("Worktree caches","Caches des Arbeitsbaums"),description:notice("Collectable ledger trees of the worktree cache that no process holds","Sammelbare Ledger-Bäume des Arbeitsbaum-Caches, die kein Prozess hält"),mechanism:{kind:"mesh-collect",category:"worktree-cache"}},
 {id:"build-outputs",label:notice("Build outputs","Build-Ausgaben"),description:notice("Git-ignored build outputs older than twelve hours that no process has open","Von Git ignorierte Build-Ausgaben, die älter als zwölf Stunden sind und die kein Prozess geöffnet hat"),mechanism:{kind:"mesh-collect",category:"build-outputs"}},
 {id:"plugin-outputs",label:notice("Plugin build outputs","Build-Ausgaben von Plugins"),description:notice("Git-ignored build outputs below ✏️s/🔌️plugins that are old enough and open nowhere: of one plugin (scope) or of every unused plugin; sealed dependency generations are never touched","Von Git ignorierte Build-Ausgaben unter ✏️s/🔌️plugins, die alt genug und nirgends geöffnet sind: eines Plugins (Scope) oder aller ungenutzten Plugins; versiegelte Abhängigkeits-Generationen bleiben unberührt"),mechanism:{kind:"plugin-outputs"}},
 {id:"dependency-generations",label:notice("Old dependency generations","Alte Abhängigkeits-Generationen"),description:notice("Dependency generations that no pointer, rollback, hold, consumer or running process names","Abhängigkeits-Generationen, die kein Zeiger, Rollback, Halt, Verbraucher oder laufender Prozess nennt"),mechanism:{kind:"cache-gc",areas:["dependencies"]}},
 {id:"repository-caches",label:notice("All repository caches","Alle Repository-Caches"),description:notice("Everything `repo cache gc` collects: retired roots, unused units and the oldest units over budget","Alles, was `repo cache gc` sammelt: ausgemusterte Wurzeln, ungenutzte Einheiten und die ältesten Einheiten über dem Budget"),mechanism:{kind:"cache-gc",areas:null}}
]);


/** ⏳️ The rules of the plugin list, from the schema: after how many days without use a plugin is `unused`. */
export const storagePolicyV1=Object.freeze(JSON.parse(readFileSync(new URL("./🧬️storage.json",import.meta.url),"utf8")).$defs.policy.const);

const DAY=86_400_000;
const pluginRoot=worktree=>join(worktree,...PLUGINS);
const pluginPrefix=id=>`${PLUGINS.join("/")}/${id}/`;
const pluginIds=worktree=>{try{return readdirSync(pluginRoot(worktree),{withFileTypes:true}).filter(item=>item.isDirectory()&&!item.name.startsWith(".")).map(item=>item.name).sort();}catch{return [];}};

function newestMs(path,deadline){
 let newest=0;const stack=[path];
 while(stack.length>0&&Date.now()<deadline){
  const current=stack.pop();let info;try{info=lstatSync(current);}catch{continue;}
  newest=Math.max(newest,info.mtimeMs);
  if(info.isDirectory())try{for(const item of readdirSync(current))stack.push(join(current,item));}catch{}
 }
 return newest;
}

function pluginRows(worktree,deadline,cancelled){
 const policy=meshPolicyV1.disk.buildOutputs,base=buildOutputsPortsV1(worktree),ports={...base,open:paths=>{const real=paths.map(path=>{try{return realpathSync(path);}catch{return path;}}),held=base.open(real);return held===null?null:new Map(paths.map((path,index)=>[path,held.get(real[index])??[]]));}},found=buildOutputsDiscoverV1(pluginRoot(worktree),policy,{deadline,cancelled});
 const prefix=PLUGINS.join("/"),rows=found.rows.map(row=>({...row,rel:`${prefix}/${row.rel}`}));
 if(rows.length===0)return {rows,partial:found.partial,unverified:false,ports};
 const ignored=ports.ignored(rows),tracked=ports.tracked(rows.map(row=>row.rel));
 if(ignored===null||tracked===null)return {rows:[],partial:found.partial,unverified:true,ports};
 return {rows:rows.filter(row=>(row.local||ignored.has(row.rel))&&!tracked.has(row.rel)),partial:found.partial,unverified:false,ports};
}

const owner=(rel)=>rel.slice(PLUGINS.join("/").length+1).split("/")[0];

function manifestPackages(worktree,deadline){
 const declared=new Map(),pruned=new Set(["node_modules",".git",".cache"]),stack=[worktree];
 let partial=false;
 while(stack.length>0){
  if(Date.now()>=deadline){partial=true;break;}
  const directory=stack.pop();let items=[];try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
  for(const item of items){
   if(item.isDirectory()&&!item.isSymbolicLink()&&!pruned.has(item.name))stack.push(join(directory,item.name));
   else if(item.name==="package.json"&&item.isFile()){
    const manifest=readJson(join(directory,item.name)),rel=directory.slice(worktree.length+1).split(/[\\/]/u),inPlugins=rel[0]===PLUGINS[0]&&rel[1]===PLUGINS[1]&&rel.length>2,id=inPlugins?rel[2]:null;
    for(const group of ["dependencies","devDependencies","optionalDependencies","peerDependencies"])for(const [name,range] of Object.entries(manifest?.[group]??{})){
     if(typeof range==="string"&&range.startsWith("workspace:"))continue;
     if(!declared.has(name))declared.set(name,new Set());declared.get(name).add(id);
    }
   }
  }
 }
 return {declared,partial};
}

/** 🔌️ The plugins below `✏️s/🔌️plugins` with what they cost and whether they are used, read-only: `bytes` of their rebuildable caches (the git-ignored build outputs the collector of build outputs can attribute to the plugin by path), `exclusiveDependencyBytes` of the packages that only the manifests of this plugin declare, sized in the current hoisted generation (never removed: the generation is sealed and shared), `lastUsedMs` as the newest write inside its build outputs (the only use evidence that the machine records per plugin), `held` when a process has one of its outputs open (or the holders cannot be told) and `unused` when `lastUsedMs` is older than `storagePolicyV1.unusedDays` or there is none. Runs in a worker thread, so the caller stays responsive; it ends at `budgetMs` with what it has (`partial`) or when `signal` aborts (`plugins` empty, `partial` true).
 * @see ../../🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs */
export async function readPluginStorageV1({worktree,meshDirectory,signal,budgetMs=120000,environment=process.env,nowMs=Date.now(),fresh=false}={}){
 const root=worktree??defaultWorktree(environment),directory=meshDirectory??meshDirectoryV1(environment),file=join(directory,"plugins.json"),held=readJson(file);
 const rule=row=>({...row,unused:row.lastUsedMs===null||nowMs-row.lastUsedMs>=storagePolicyV1.unusedDays*DAY});
 if(!fresh&&held!==undefined&&held.partial===false&&Array.isArray(held.plugins)&&nowMs-held.atMs<=meshPolicyV1.disk.census.refreshMilliseconds)return {plugins:held.plugins.map(rule),partial:false};
 if(aborted(signal))return {plugins:[],partial:true};
 const result=await runJob({kind:"read",worktree:root,budgetMs,nowMs},{signal,directory,kill:true,progress:()=>{}}).catch(()=>({plugins:[],partial:true}));
 if(!result.partial&&!aborted(signal))try{mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify({atMs:nowMs,partial:false,plugins:result.plugins}));}catch{}
 return result;
}

function readJob(job){
 const {worktree,budgetMs,nowMs}=job,end=Date.now()+budgetMs,ids=pluginIds(worktree);
 const listed=pluginRows(worktree,Date.now()+budgetMs*0.6,()=>false),holders=listed.rows.length===0?new Map():listed.ports.open(listed.rows.map(row=>row.path));
 const by=new Map(ids.map(id=>[id,{bytes:0,last:0,held:false,files:0}])),sizing=Math.max(1,Math.floor((end-Date.now())*0.2/Math.max(1,listed.rows.length)));
 for(const row of listed.rows){
  const entry=by.get(owner(row.rel));if(entry===undefined)continue;
  entry.bytes+=buildOutputsSizeV1(row.path,Math.min(end,Date.now()+sizing*4)).bytes;
  entry.last=Math.max(entry.last,newestMs(row.path,Math.min(end,Date.now()+sizing*4)));
  entry.files++;
  if(holders===null||(holders.get(row.path)??[]).length>0)entry.held=true;
 }
 const manifests=manifestPackages(worktree,Math.max(Date.now(),end-Math.floor(budgetMs*0.25))),exclusive=new Map(ids.map(id=>[id,0])),generation=join(worktree,"node_modules");
 for(const [name,users] of manifests.declared){
  if(users.size!==1)continue;
  const id=[...users][0];
  if(id===null||!exclusive.has(id)||Date.now()>=end)continue;
  exclusive.set(id,exclusive.get(id)+meshTreeSizeV1(join(generation,...name.split("/")),Math.min(end,Date.now()+200)).bytes);
 }
 const plugins=ids.map(id=>{const entry=by.get(id),lastUsedMs=entry.last>0?Math.round(entry.last):null;return {id,bytes:entry.bytes,exclusiveDependencyBytes:exclusive.get(id),lastUsedMs,held:entry.held,unused:lastUsedMs===null||nowMs-lastUsedMs>=storagePolicyV1.unusedDays*DAY};});
 plugins.sort((left,right)=>right.bytes-left.bytes||(left.id<right.id?-1:1));
 return {plugins,partial:listed.partial||listed.unverified||manifests.partial||Date.now()>=end};
}

function collectJob(job,progress){
 const {worktree,scopes,dryRun,cancelFile,startedMs,nowMs,deadlineMs}=job,policy=meshPolicyV1.disk.buildOutputs;
 const cancelled=()=>{try{return statSync(cancelFile).mtimeMs>=startedMs;}catch{return false;}};
 const chosen=scopes==="unused"?readJob({worktree,budgetMs:Math.min(60000,deadlineMs),nowMs}).plugins.filter(row=>row.unused).map(row=>row.id):scopes;
 const listed=pluginRows(worktree,Date.now()+Math.min(policy.discoverMilliseconds,deadlineMs),cancelled),prefixes=chosen.map(pluginPrefix);
 const eligible=listed.rows.filter(row=>prefixes.some(prefix=>`${row.rel}/`.startsWith(prefix)));
 if(eligible.length===0)return {bytes:0,rows:[],scopes:chosen,cancelled:cancelled(),partial:listed.partial,unverified:listed.unverified};
 const result=buildOutputsCollectV1(worktree,policy,nowMs,listed.ports,{eligible,dryRun,cancelled,deadline:Date.now()+deadlineMs,progress:({row})=>progress(row)});
 return {bytes:result.bytes,rows:result.rows,scopes:chosen,cancelled:result.note==="cancelled",partial:listed.partial,note:result.note};
}

function runJob(job,{signal,directory,kill=false,progress}){
 return new Promise((done,fail)=>{
  const cancelFile=join(directory,"plugin-outputs.cancel"),worker=new Worker(fileURLToPath(import.meta.url),{workerData:{storageJob:true,...job,cancelFile,startedMs:Date.now()}});
  const stop=()=>{try{mkdirSync(directory,{recursive:true});writeFileSync(cancelFile,String(Date.now()));}catch{}setTimeout(()=>worker.terminate(),kill?0:30000).unref();};
  if(aborted(signal))stop();else signal?.addEventListener("abort",stop,{once:true});
  worker.on("message",message=>{if(message.progress!==undefined)progress(message.progress);else{signal?.removeEventListener("abort",stop);done(message.result);}});
  worker.on("error",fail);
  worker.on("exit",code=>{signal?.removeEventListener("abort",stop);if(code!==0)fail(new Error(`storage worker exited with ${code}`));});
 });
}

async function pluginOutputs(row,context,environment,worktree,dryRun,progress){
 const ids=pluginIds(worktree);
 if(context.scope!==undefined&&!ids.includes(context.scope))throw new Error(`unknown plugin: ${context.scope}`);
 const directory=context.meshDirectory??meshDirectoryV1(environment),size=value=>value>=2**30?`${Math.round(value/2**30*100)/100} GiB`:`${Math.round(value/2**20*10)/10} MiB`;
 return runJob({kind:"collect",worktree,scopes:context.scope===undefined?"unused":[context.scope],dryRun,nowMs:context.nowMs??Date.now(),deadlineMs:context.budgetMs??meshPolicyV1.disk.buildOutputs.collectMilliseconds},{signal:context.signal,directory,progress:entry=>progress(notice(`${entry.rel}: ${entry.state} ${size(entry.bytes)}${entry.reason===undefined?"":` (${entry.reason})`}`,`${entry.rel}: ${entry.state} ${size(entry.bytes)}${entry.reason===undefined?"":` (${entry.reason})`}`))});
}

function defaultWorktree(environment=process.env){
 const worktree=readJson(join(meshEntryDirectoryV1(environment,meshPlatformV1()),"entry.json"))?.worktree;
 return typeof worktree==="string"?worktree:process.cwd();
}

function readPartitionPolicy(worktree){
 const policy=readJson(join(worktree,...POLICY));
 return Object.entries(policy?.partitions??{}).filter(([,row])=>typeof row.directory==="string"&&row.directory.startsWith(".cache/b/")).map(([id,row])=>({id,directory:row.directory,limitBytes:Number.isSafeInteger(row.capacityBytes)?row.capacityBytes:null}));
}

/** 📊️ Reads the storage of the repository of this machine: the categories of the disk census (the last one when it is younger than `statusCacheMilliseconds`, else a new walk within the share of `budgetMs`) folded into cache, source and state without counting a byte twice, and the `.cache/b/*` partitions of the budget policy against their capacity. Never blocks longer than `budgetMs` plus one directory read; a cancelled or short read answers what it has with `partial` true.
 * @see ../../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs */
export async function readStorageV1({worktree,meshDirectory,signal,budgetMs=20000,environment=process.env,nowMs=Date.now()}={}){
 const root=worktree??defaultWorktree(environment),directory=meshDirectory??meshDirectoryV1(environment),platform=meshPlatformV1(),started=Date.now(),policy=meshPolicyV1.disk;
 let partial=aborted(signal),rows=[];
 const file=join(directory,"disk.json"),held=readJson(file);
 if(held!==undefined&&Array.isArray(held.categories)&&nowMs-held.atMs<=policy.statusCacheMilliseconds)rows=held.categories;
 else if(!partial){
  rows=meshDiskCensusV1(platform,environment,Math.max(1,Math.floor(budgetMs*0.7)));
  try{mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify({atMs:Date.now(),categories:rows}));}catch{}
 }
 const byName=new Map(rows.map(row=>[row.name,row])),categories=[];
 for(const [id,rule] of Object.entries(storageCategoriesV1)){
  const row=byName.get(id);
  if(row===undefined)continue;
  const known=row.bytes!==null&&row.bytes!==undefined;
  if(!known||row.partial)partial=true;
  const inside=(rule.minus??[]).reduce((sum,name)=>sum+(byName.get(name)?.bytes??0),0);
  categories.push({id,kind:rule.kind,bytes:known?Math.max(0,row.bytes-inside):0,files:known?Math.max(0,(row.files??0)):0,clearable:rule.clearable,label:rule.label});
 }
 categories.sort((left,right)=>right.bytes-left.bytes);
 const partitions=[],policies=readPartitionPolicy(root),end=started+budgetMs;
 for(const [index,row] of policies.entries()){
  const left=end-Date.now();
  if(aborted(signal)||left<=0){partial=true;break;}
  const size=meshTreeSizeV1(join(root,...row.directory.split("/")),Date.now()+left/(policies.length-index));
  if(size.partial)partial=true;
  partitions.push({id:row.id,path:row.directory,bytes:size.bytes,limitBytes:row.limitBytes});
 }
 const sum=kind=>categories.filter(row=>row.kind===kind).reduce((total,row)=>total+row.bytes,0),cacheBytes=sum("cache"),sourceBytes=sum("source"),stateBytes=sum("state");
 const read=aborted(signal)?{plugins:[],partial:true}:await readPluginStorageV1({worktree:root,meshDirectory:directory,signal,budgetMs:Math.max(1000,end-Date.now()),environment,nowMs});
 return {version:1,observedAtMs:nowMs,totalBytes:cacheBytes+sourceBytes+stateBytes,cacheBytes,sourceBytes,stateBytes,partial:partial||read.partial,categories,partitions,plugins:read.plugins};
}

function agedBytes(category,environment,nowMs,deadline,stop=()=>false){
 const policy=meshPolicyV1.disk;let bytes=0,partial=false;
 const out=()=>{if(stop()||Date.now()>=deadline){partial=true;return true;}return false;};
 const size=(path,skip)=>{const row=meshTreeSizeV1(path,deadline,skip);if(row.partial)partial=true;return row.bytes;};
 if(category.mode==="files-aged"){
  const limit=nowMs-policy.cacheDays*86_400_000;
  for(const base of category.roots){
   const stack=[base];
   while(stack.length>0&&!out()){
    const directory=stack.pop();let items=[];try{items=readdirSync(directory,{withFileTypes:true});}catch{continue;}
    for(const item of items){
     const path=join(directory,item.name);
     if(item.isDirectory())stack.push(path);
     else try{const info=lstatSync(path);if(info.mtimeMs<limit)bytes+=info.blocks===undefined?info.size:info.blocks*512;}catch{}
    }
   }
  }
 }else if(category.mode==="aged"){
  const days=category.name==="build-views"?policy.viewDays:policy.runLogDays;
  for(const base of category.roots){
   let items=[];try{items=readdirSync(base,{withFileTypes:true});}catch{}
   for(const item of items){
    if(out())break;
    if(category.suffix!==undefined&&!item.name.endsWith(category.suffix))continue;
    const path=join(base,item.name);
    try{if(nowMs-lstatSync(path).mtimeMs>=days*86_400_000)bytes+=size(path);}catch{}
   }
  }
 }else if(category.mode==="seals"){
  const protectedDigest=readJson(join(meshEntryDirectoryV1(environment,meshPlatformV1()),"state.json"))?.digest;
  for(const base of category.roots){
   let seals=[];try{seals=readdirSync(base,{withFileTypes:true}).filter(item=>item.isDirectory()&&/^[0-9a-f]{64}$/u.test(item.name)).map(item=>({name:item.name,time:lstatSync(join(base,item.name)).mtimeMs})).sort((left,right)=>right.time-left.time);}catch{}
   for(const seal of seals.slice(policy.keepSeals))if(seal.name!==protectedDigest&&!out())bytes+=size(join(base,seal.name));
  }
 }else for(const path of category.roots)if(!out())bytes+=size(path,category.skip);
 return {bytes,partial};
}

function meshPlanJob(job){
 const {environment,category:name,nowMs,deadlineMs,cancelFile,startedMs}=job,stop=()=>{try{return statSync(cancelFile).mtimeMs>=startedMs;}catch{return false;}},deadline=Date.now()+deadlineMs;
 const category=meshDiskPlanV1(meshPlatformV1(),environment,undefined,name==="build-outputs"?Math.min(meshPolicyV1.disk.buildOutputs.discoverMilliseconds,deadlineMs):1).find(item=>item.name===name);
 if(category===undefined)return {bytes:0,exact:false,partial:false,missing:true};
 if(category.mode==="build-outputs"){
  if(typeof category.worktree!=="string"||category.outputs.length===0)return {bytes:0,exact:!category.partial&&!category.unverified,partial:category.partial===true,rows:[]};
  const result=buildOutputsCollectV1(category.worktree,meshPolicyV1.disk.buildOutputs,nowMs,category.ports,{eligible:category.outputs,dryRun:true,cancelled:stop,deadline});
  const partial=category.partial===true||result.note!==undefined;
  return {bytes:result.rows.filter(item=>item.state==="would-remove").reduce((sum,item)=>sum+item.bytes,0),exact:!partial,partial,rows:result.rows};
 }
 const aged=agedBytes(category,environment,nowMs,deadline,stop);
 return {bytes:aged.bytes,exact:!aged.partial&&["aged","files-aged","seals"].includes(category.mode),partial:aged.partial};
}

function textBytes(text,patterns){
 let bytes=0,count=0;
 for(const pattern of patterns)for(const match of text.matchAll(pattern)){bytes+=sizeOf(match[match.length-2],match[match.length-1]);count++;}
 return {bytes,count};
}

function runLines(command,args,{signal,onLine=()=>{},cwd,environment=process.env,timeoutMs=1_800_000}){
 return new Promise(done=>{
  const lines=[];let tail="",finished=false,cancelled=false;
  const child=spawn(command,args,{cwd,env:environment,shell:process.platform==="win32",stdio:["ignore","pipe","pipe"],windowsHide:true});
  const push=chunk=>{tail+=chunk.toString("utf8");const parts=tail.split(/\r?\n/u);tail=parts.pop();for(const line of parts)if(line.trim()!==""){lines.push(line);onLine(line);}};
  const stop=()=>{cancelled=true;try{child.kill("SIGTERM");}catch{}setTimeout(()=>{try{child.kill("SIGKILL");}catch{}},5000).unref();};
  const timer=setTimeout(stop,timeoutMs);
  if(aborted(signal))stop();else signal?.addEventListener("abort",stop,{once:true});
  child.stdout.on("data",push);child.stderr.on("data",push);
  const end=code=>{if(finished)return;finished=true;clearTimeout(timer);signal?.removeEventListener("abort",stop);if(tail.trim()!==""){lines.push(tail);onLine(tail);}done({code,lines,cancelled:cancelled||aborted(signal)});};
  child.on("error",()=>end(null));child.on("close",end);
 });
}

const SIZE="([\\d.]+) (B|KiB|MiB|GiB|TiB)";
const WOULD=[new RegExp(`Would remove \\d+ entr(?:y|ies), ${SIZE}`,"gu"),new RegExp(`${SIZE} to reclaim`,"gu")];
const REMOVED=[new RegExp(`Removed \\d+ entr(?:y|ies), ${SIZE}`,"gu"),new RegExp(`${SIZE} (?:freed|reclaimed)`,"gu")];

function repoCommand(context){return context.repo??["repo"];}

function gcArguments(target,dryRun){
 return ["--language=en","cache","gc",...dryRun?["--dry-run"]:[],...target.mechanism.areas===null?[]:[`--area=${target.mechanism.areas.join(",")}`]];
}

async function dependencyCandidates(worktree){
 const store=join(worktree,".cache","b","d","m");
 const unbound=(()=>{
  try{
   const scopes=readdirSync(join(store,"pointer")).map(name=>readJson(join(store,"pointer",name))?.scope).filter(scope=>typeof scope==="string");
   const bound=new Set(readdirSync(join(store,"consumer")).flatMap(name=>(readJson(join(store,"consumer",name))?.rows??[]).map(row=>row.scope)));
   return scopes.filter(scope=>!bound.has(scope)).sort();
  }catch{return [];}
 })();
 try{
  const module=await import(pathToFileURL(join(fileURLToPath(new URL(".",import.meta.url)),"..","..","..","📚️library","⚡️caching","🚀️bootstrap","📦️dependencies","♻️collection","🟦️.ts")).href);
  const plan=module.inspectDependencyGenerationCollectionV1(store);
  const keys=plan.candidates.map(row=>row.key);
  return {keys,bytes:keys.reduce((sum,key)=>sum+meshTreeSizeV1(join(store,"j",key)).bytes,0),exact:true,unbound,refused:plan.refused};
 }catch{return {keys:[],bytes:0,exact:false,unbound,refused:undefined};}
}

/** 🔭️ Plans one clear without removing anything: `bytes` that it would free (`exact` when the mechanism's own dry run named them, otherwise the most it could free), `rows` of the build-output dry run, the `lines` a dry run of `repo cache gc` printed and, for dependency generations, the candidate `keys` and the scopes whose lock no consumer binds (`unboundScopes`).
 * @see ../../🔁️replica/🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs */
export async function planClearV1(target,context={}){
 const row=resolveTarget(target);
 if(row===undefined)throw new Error(`unknown storage target: ${typeof target==="string"?target:target?.id}`);
 const environment=context.environment??process.env,worktree=context.worktree??defaultWorktree(environment),nowMs=context.nowMs??Date.now(),deadline=Date.now()+(context.budgetMs??60000);
 if(row.mechanism.kind==="mesh-collect"){
  const result=await runJob({kind:"mesh-plan",environment,category:row.mechanism.category,nowMs,deadlineMs:context.budgetMs??60000},{signal:context.signal,directory:context.meshDirectory??meshDirectoryV1(environment),progress:()=>{}});
  if(result.missing===true)return {target:row.id,bytes:0,exact:false,partial:false,rows:[],notice:notice("This machine has no such category","Diese Maschine hat keine solche Kategorie")};
  return {target:row.id,bytes:result.bytes,exact:result.exact,partial:result.partial||aborted(context.signal),...result.rows===undefined?{}:{rows:result.rows}};
 }
 if(row.mechanism.kind==="plugin-outputs"){
  const result=await pluginOutputs(row,context,environment,worktree,true,()=>{});
  return {target:row.id,bytes:result.bytes,exact:result.partial!==true,partial:result.partial===true||result.cancelled===true,rows:result.rows,scopes:result.scopes,cancelled:result.cancelled,...context.scope===undefined?{}:{scope:context.scope}};
 }
 if(row.id==="dependency-generations"){
  const found=await dependencyCandidates(worktree);
  return {target:row.id,bytes:found.bytes,exact:found.exact,partial:false,keys:found.keys,unboundScopes:found.unbound,...found.refused===undefined?{}:{refused:found.refused}};
 }
 const ran=await runLines(repoCommand(context)[0],[...repoCommand(context).slice(1),...gcArguments(row,true)],{signal:context.signal,cwd:worktree,environment,timeoutMs:context.timeoutMs});
 const text=ran.lines.join("\n"),{bytes}=textBytes(text,WOULD);
 return {target:row.id,bytes,exact:!ran.cancelled,partial:ran.cancelled,cancelled:ran.cancelled,lines:ran.lines.slice(-40)};
}

function runCollect(target,context,environment,worktree,progress){
 const directory=context.meshDirectory??meshDirectoryV1(environment),log=join(directory,"collect.jsonl"),cancel=join(directory,"collect.cancel");
 return new Promise((done,fail)=>{
  const worker=new Worker(fileURLToPath(import.meta.url),{workerData:{storageCollect:true,directory,category:target.mechanism.category,environment}});
  let size=0;try{size=statSync(log).size;}catch{}
  const poll=setInterval(()=>{
   try{
    const text=readFileSync(log,"utf8").slice(size);size+=Buffer.byteLength(text);
    for(const line of text.split("\n")){if(line.trim()==="")continue;try{const row=JSON.parse(line);if(row.en!==undefined)progress(notice(row.en,row.de??row.en));else if(row.state==="step")progress(notice(`${row.name??target.id}: ${gib(row.bytes)} freed`,`${row.name??target.id}: ${gib(row.bytes)} freigegeben`));}catch{}}
   }catch{}
  },300);
  const cancelNow=()=>{try{mkdirSync(directory,{recursive:true});writeFileSync(cancel,String(Date.now()));}catch{}setTimeout(()=>worker.terminate(),30000).unref();};
  if(aborted(context.signal))cancelNow();else context.signal?.addEventListener("abort",cancelNow,{once:true});
  worker.on("message",message=>{clearInterval(poll);context.signal?.removeEventListener("abort",cancelNow);done(message);});
  worker.on("error",error=>{clearInterval(poll);fail(error);});
  worker.on("exit",code=>{clearInterval(poll);if(code!==0)fail(new Error(`collect worker exited with ${code}`));});
 });
}

async function clearTarget(target,context){
 const row=resolveTarget(target);
 if(row===undefined)throw new Error(`unknown storage target: ${typeof target==="string"?target:target?.id}`);
 const environment=context.environment??process.env,worktree=context.worktree??defaultWorktree(environment),log=[];
 const progress=message=>{log.push(message);context.progress?.(message);};
 progress(notice(`Clearing ${row.label.en}`,`${row.label.de} werden geleert`));
 if(aborted(context.signal))return {target:row.id,freedBytes:0,cancelled:true,log};
 if(row.mechanism.kind==="mesh-collect"){
  const result=await runCollect(row,context,environment,worktree,progress),step=result.steps.find(item=>item.name===row.mechanism.category);
  const freedBytes=step?.bytes??0;
  progress(notice(`${row.label.en}: ${gib(freedBytes)} freed`,`${row.label.de}: ${gib(freedBytes)} freigegeben`));
  return {target:row.id,freedBytes,cancelled:result.cancelled===true||aborted(context.signal),log,steps:result.steps};
 }
 if(row.mechanism.kind==="plugin-outputs"){
  const result=await pluginOutputs(row,context,environment,worktree,false,progress),freedBytes=result.rows.filter(item=>item.state==="removed").reduce((sum,item)=>sum+item.bytes,0);
  progress(notice(`${row.label.en}: ${gib(freedBytes)} freed`,`${row.label.de}: ${gib(freedBytes)} freigegeben`));
  return {target:row.id,freedBytes,cancelled:result.cancelled===true||aborted(context.signal),log,scopes:result.scopes,rows:result.rows,...context.scope===undefined?{}:{scope:context.scope}};
 }
 const ran=await runLines(repoCommand(context)[0],[...repoCommand(context).slice(1),...gcArguments(row,false)],{signal:context.signal,cwd:worktree,environment,timeoutMs:context.timeoutMs,onLine:line=>progress(notice(line,line))});
 const {bytes}=textBytes(ran.lines.join("\n"),REMOVED);
 return {target:row.id,freedBytes:bytes,cancelled:ran.cancelled,exitCode:ran.code,log};
}

/** 🧹️ Clears one target through its existing mechanism: a mesh collect restricted to the one category (run in a worker thread so the caller stays responsive; cancellation asks the collector to stop, which it does between trees), the build-output collector for plugins, or `repo cache gc` (cancellation ends the process). Whatever is held, open, leased, too young or unverifiable is kept by those mechanisms; nothing else is ever removed. `freedBytes` is only what this clear removed (the sum of the bytes the mechanism measured on each tree it removed, never a change of the volume's free space); `volumeDeltaBytes` is that change of free space, which other processes also move, or null; `log` holds the progress notices.
 * @see ../../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs */
export async function clearV1(target,context={}){
 const environment=context.environment??process.env,before=volumeFree(environment),result=await clearTarget(target,context);
 return {...result,volumeDeltaBytes:delta(before,volumeFree(environment))};
}

const fleetKind=name=>{
 if(!name.includes("/"))return "cache";
 const [group,...rest]=name.split("/"),plain=decodeURIComponent(rest.join("/")).replaceAll("️","");
 if(group==="cache")return plain==="f"?"state":"cache";
 return plain===".git"||plain.startsWith(".🧬semio")?"state":[".venv",".nx",".cargo",".repo",".boot-recovery-guards"].includes(plain)?"cache":"source";
};

/** 🌐️ The storage of every origin that its published `partitions.json` (written by the machine's own census, `atMs` is its age) answers with: the free and total bytes of its volume and the bytes of each partition folded into cache (`.cache/b/*` images and `.cache/*` but the replica state), state (`.cache/f`, `.git`, `.🧬semio`) and source (every other top-level folder), with `partial` when a walk ended early. The finer categories of the disk census (`disk.json` of the mesh) are not published by any machine.
 * @see ../../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs */
export function readFleetStorageDetailV1({storeRoot,nowMs=Date.now()}){
 const origins=join(storeRoot,"v1","origins"),machines={};
 let names=[];try{names=readdirSync(origins);}catch{}
 for(const origin of names.sort()){
  const file=readJson(join(origins,origin,"partitions.json"));
  if(file===undefined||!Array.isArray(file.partitions)||!Number.isSafeInteger(file.atMs))continue;
  const sums={cache:0,state:0,source:0};
  for(const row of file.partitions)if(typeof row.name==="string"&&Number.isSafeInteger(row.bytes))sums[fleetKind(row.name)]+=row.bytes;
  const volume=file.volume,disk=Number.isSafeInteger(volume?.freeBytes)&&Number.isSafeInteger(volume?.totalBytes)?{freeBytes:volume.freeBytes,totalBytes:volume.totalBytes}:undefined;
  machines[origin]={atMs:file.atMs,ageMs:Math.max(0,nowMs-file.atMs),partial:file.partitions.some(row=>row.partial===true),storage:{totalBytes:sums.cache+sums.state+sums.source,cacheBytes:sums.cache,stateBytes:sums.state,sourceBytes:sums.source},...disk===undefined?{}:{disk}};
 }
 return {machines};
}

/** 🌐️ The fleet projection the machine list shows: per origin `{atMs, storage:{totalBytes, cacheBytes}, disk:{freeBytes, totalBytes}}`, keys omitted that the origin never published. */
export function readFleetStorageV1({storeRoot,nowMs=Date.now()}){
 const detail=readFleetStorageDetailV1({storeRoot,nowMs}).machines,machines={};
 for(const [origin,row] of Object.entries(detail))machines[origin]={atMs:row.atMs,storage:{totalBytes:row.storage.totalBytes,cacheBytes:row.storage.cacheBytes},...row.disk===undefined?{}:{disk:row.disk}};
 return {machines};
}

if(!isMainThread&&workerData?.storageJob){
 parentPort.postMessage({result:workerData.kind==="read"?readJob(workerData):workerData.kind==="mesh-plan"?meshPlanJob(workerData):collectJob(workerData,row=>parentPort.postMessage({progress:row}))});
}

if(!isMainThread&&workerData?.storageCollect){
 const {directory,category,environment}=workerData,policy=meshPolicyV1.disk;
 const result=meshCollectV1(directory,meshPlatformV1(),environment,policy.floorBytes,Date.now(),{only:[category],free:()=>policy.floorBytes});
 parentPort.postMessage({steps:result.steps,cancelled:result.cancelled===true});
}

if(isMainThread&&process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const [command,worktree,id,scope]=process.argv.slice(2),controller=new AbortController(),out=value=>process.stdout.write(`${JSON.stringify(value)}\n`);
 for(const name of ["SIGTERM","SIGINT"])process.on(name,()=>controller.abort());
 const finish=code=>process.stdout.write("",()=>process.exit(code));
 if(command==="plugins"&&worktree!==undefined){out(await readPluginStorageV1({worktree,signal:controller.signal,fresh:true}));finish(0);}
 else if(command==="plugins"&&worktree!==undefined){out(await readPluginStorageV1({worktree,signal:controller.signal,fresh:true}));finish(0);}
 else if(command==="storage"&&worktree!==undefined){out({storage:await readStorageV1({worktree,signal:controller.signal}),targets:storageTargetsV1});finish(0);}
 else if(command==="plan"&&worktree!==undefined&&id!==undefined){out(await planClearV1(id,{worktree,signal:controller.signal,scope}));finish(0);}
 else if(command==="clear"&&worktree!==undefined&&id!==undefined){
  const result=await clearV1(id,{worktree,signal:controller.signal,scope,progress:message=>out({phase:"progress",message})});
  out({phase:"done",freedBytes:result.freedBytes,cancelled:result.cancelled,target:result.target});finish(0);
 }
 else finish(2);
}
