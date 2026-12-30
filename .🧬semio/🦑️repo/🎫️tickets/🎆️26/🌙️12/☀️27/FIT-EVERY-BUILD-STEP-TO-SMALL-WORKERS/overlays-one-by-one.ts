/** 🪜️ The rule of the collector `land-overlays` (older than 72 h, never the 2 newest, rescue first), one overlay after another and oldest first, so that room comes back at once instead of after the survey of all. Uses the collector's own functions; stage overlays only, no pool, warm slot or trash.
 * The comparison may take 20 minutes per overlay (the collector's 120 s also count the walk, which alone is longer on a busy hub); it compares and rescues the same. usage: bun overlays-one-by-one.ts dry|run <minutes> */
import {readdirSync,statfsSync} from "node:fs";
import {spawn} from "node:child_process";
import {homedir} from "node:os";
import {createInterface} from "node:readline";
import {join} from "node:path";
const build=join(import.meta.dir,"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {stageRemoverV1,stageFolderV1,stageCleanerLockV1,stageLabelV1,cacheStageLockHeldV1}=await import(join(build,"🧹️cache-gc/🪣️stage-sweep/🟦️.ts"));
const {remoteCleanOpenedV1}=await import(join(build,"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts"));
const {holdersBelowV1}=await import(join(build,"../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts"));
const {landOverlayBaseLockedV1}=await import(join(build,"🚉️land/🏷️checkout/🟦️.ts"));
const mode=process.argv[2],end=Date.now()+Number(process.argv[3]??40)*60_000,base=join(homedir(),".l","3f08"),rescue=join(homedir(),".l",".r"),limit=72*3_600_000,keep=2;
const free=()=>{const row=statfsSync(base);return Number(row.bavail)*row.bsize/2**30;},alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const git=mode==="run"?spawn("git",["cat-file","--batch-check"],{cwd:join(build,"../../../../../.."),stdio:["pipe","pipe","ignore"]}):undefined,waiting:((line:string)=>void)[]=[];
if(git)createInterface({input:git.stdout!}).on("line",line=>waiting.shift()?.(line));
git?.on("close",()=>{for(const answer of waiting.splice(0))answer("");});
const recorded=async(_:string,ids:readonly string[])=>{const lines=ids.map(()=>new Promise<string>(done=>{waiting.push(done);}));if(ids.length&&git?.exitCode===null)git.stdin!.write(ids.join("\n")+"\n");else if(ids.length)throw new Error("git ended");const held=(await Promise.all(lines)).map(line=>line.split(" "));return new Set(held.filter(parts=>parts[1]==="blob").map(parts=>parts[0]!));};
const youngInside=(path:string)=>new Promise<string|undefined>(done=>{const since=new Date(Date.now()-limit),two=(value:number)=>String(value).padStart(2,"0"),text=`${since.getFullYear()}-${two(since.getMonth()+1)}-${two(since.getDate())} ${two(since.getHours())}:${two(since.getMinutes())}:${two(since.getSeconds())}`,child=spawn("/usr/bin/find",["-x",path,"-newermt",text,"-print","-quit"],{stdio:["ignore","pipe","pipe"]});let out="",problem="";child.stdout!.on("data",chunk=>{out+=chunk;});child.stderr!.on("data",chunk=>{problem+=chunk;});child.on("close",code=>done(out.trim()!==""?"a write inside is younger than 72 h: "+out.trim().slice(-120):code!==0||problem!==""?"unreadable: "+problem.trim().slice(0,160):undefined));});
if(mode!=="dry"&&mode!=="run")throw new Error("dry or run");
if(landOverlayBaseLockedV1(base,alive)){console.log("the base is locked by a live process");process.exit(3);}
const release=mode==="dry"?()=>{}:stageCleanerLockV1(base,rescue);
if(release===undefined){console.log("another cleaner holds the base");process.exit(3);}
try{
 const remover=await stageRemoverV1({folder:base,nowMs:Date.now(),stageRoot:join(homedir(),".local","share","semio"),rescue:{root:rescue},recorded,limits:{milliseconds:20*60_000,files:200_000,bytes:8*2**30},write:line=>console.log("  "+line.split(" / ")[0])});
 const openedNow=async()=>{const rows=await remoteCleanOpenedV1()();if(rows===null)throw new Error("open files cannot be listed");return rows;};let opened=await openedNow();
 const rows=readdirSync(base).filter(stageFolderV1).map(name=>({name,used:remover.usedAt(name) as number})).sort((a,b)=>a.used-b.used),old=rows.slice(0,Math.max(0,rows.length-keep)).filter(row=>Date.now()-row.used>limit);
 console.log(`${rows.length} stage overlays, ${old.length} older than 72 h and not among the ${keep} newest; free ${free().toFixed(2)} GiB`);
 const ahead=new Map<string,Promise<string|undefined>>(),survey=(name:string)=>{let row=ahead.get(name);if(row===undefined)ahead.set(name,row=youngInside(join(base,name)));return row;};
 for(const [index,{name,used}] of old.entries()){
  if(landOverlayBaseLockedV1(base,alive)||Date.now()>end){console.log("stopped: base locked or time spent");break;}
  const holders=holdersBelowV1(opened,join(base,name)),facts=`${name} ${((Date.now()-used)/3_600_000).toFixed(1)} h lock=${cacheStageLockHeldV1(join(base,name)+".lock")} session=${remover.owners.has(stageLabelV1(name))} mounted=${remover.mounted(name)} open=${holders.length} stage=${remover.staged(name)??"-"}`;
  if(mode==="dry"){console.log(facts);continue;}
  if(holders.length>0){console.log("kept, open: "+facts);continue;}
  opened=await openedNow();if(holdersBelowV1(opened,join(base,name)).length>0){console.log("kept, opened meanwhile: "+facts);continue;}
  const started=Date.now(),before=free(),reasons=survey(name);for(const next of old.slice(index+1,index+3))void survey(next.name);
  const reason=await reasons,surveyed=Date.now();
  if(reason!==undefined){console.log(`kept, ${reason}: ${facts}`);continue;}
  const gone=await remover.remove(name,"older than the bound");
  console.log(`${new Date().toISOString()} ${gone?"removed":"kept"} ${name}: free ${before.toFixed(2)} -> ${free().toFixed(2)} GiB in ${Math.round((Date.now()-started)/1000)} s, of it survey ${Math.round((surveyed-started)/1000)}`);
 }
}finally{git?.stdin!.end();release();}
