/** 🛤️ Old stage overlays of this hub, by the rule of the collector `land-overlays` (older than 72 h, never the 2 newest, looked at again right before, what only it holds saved first, journal), in two lanes: one overlay is compared while the one before it is deleted, one of each at most. Order: the names in `🗑️generated/overlay-order.txt` first (read anew for each), then the oldest.
 * Both lanes pause above load 70 (OVERLAY_LOAD); stops at 40 GiB free (OVERLAY_GOAL), after the time given, and when the first five brought less than 1 GiB (free room plus growth of the shared store).
 * OVERLAY_SINGLE=1: one overlay at a time, compared and deleted before the next. `overlays-held-back.py` runs it and stops the whole group while the machine is short.
 * usage: bun overlays-two-lanes.ts dry|run <minutes> [most overlays] */
import {spawn} from "node:child_process";
import {existsSync,readdirSync,readFileSync,statfsSync} from "node:fs";
import {homedir,loadavg} from "node:os";
import {join} from "node:path";
import {createInterface} from "node:readline";
const build=join(import.meta.dir,"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),HOUR=3_600_000,GiB=2**30;
const {stageRemoverV1,stageFolderV1,stageCleanerLockV1,stageLabelV1,stageTrashV1,stageReasonsV1,cacheStageLockHeldV1,releaseStageOverlayV1,rescueStageFilesV1,stageLiveRootV1,stageRefreshedV1,stageDeferralFileV1,stageDeferredUntilV1}=await import(join(build,"🧹️cache-gc/🪣️stage-sweep/🟦️.ts"));
const {remoteCleanOpenedV1}=await import(join(build,"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts")),{holdersBelowV1}=await import(join(build,"../🧼️workspace-cleanup/🏠️local-outputs/🟦️.ts")),{landOverlayBaseLockedV1}=await import(join(build,"🚉️land/🏷️checkout/🟦️.ts"));
if(process.argv[2]==="trash"){const remover=await stageRemoverV1({folder:process.argv[3],nowMs:Date.now(),rescue:{root:process.argv[4],budgetBytes:0}});for(const name of process.argv.slice(5))await remover.trash(name);process.exit(0);}
const mode=process.argv[2],end=Date.now()+Number(process.argv[3]??60)*60_000,most=Number(process.argv[4]??99),host=join(homedir(),".l"),base=join(host,"3f08"),rescue={root:join(host,".r"),budgetBytes:4*GiB},limit=72*HOUR,keep=2,signal=new AbortController().signal;
if(mode!=="dry"&&mode!=="run")throw new Error("dry or run");
const say=(line:string)=>console.log(new Date().toTimeString().slice(0,8)+" "+line),free=()=>{const row=statfsSync(base);return Number(row.bavail)*row.bsize/GiB;},store=()=>{try{return JSON.parse(readFileSync(join(homedir(),".cache/semio/cas/v1/usage.json"),"utf8")).bytes/GiB as number;}catch{return NaN;}},alive=(pid:number)=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
const LOAD=Number(process.env.OVERLAY_LOAD??70),GOAL=Number(process.env.OVERLAY_GOAL??40);
const calm=async()=>{let told=false;while(loadavg()[0]!>LOAD){if(!told)say(`paused, load ${loadavg()[0]!.toFixed(0)}`);told=true;await Bun.sleep(15_000);}};
const release=mode==="dry"?()=>{}:stageCleanerLockV1(base,rescue.root);
if(release===undefined||landOverlayBaseLockedV1(base,alive)){say("another cleaner or a landing holds the base");process.exit(3);}
const git=spawn("git",["cat-file","--batch-check"],{cwd:join(build,"../../../../../.."),stdio:["pipe","pipe","ignore"]}),waiting:((line:string)=>void)[]=[];
createInterface({input:git.stdout!}).on("line",line=>waiting.shift()?.(line));
const recorded=async(_:string,ids:readonly string[])=>{if(!ids.length)return new Set<string>();if(git.exitCode!==null)throw new Error("git ended");const lines=ids.map(()=>new Promise<string>(done=>{waiting.push(done);}));git.stdin!.write(ids.join("\n")+"\n");return new Set((await Promise.all(lines)).map(line=>line.split(" ")).filter(parts=>parts[1]==="blob").map(parts=>parts[0]!));};
const youngInside=(path:string)=>new Promise<string|undefined>(done=>{const at=new Date(Date.now()-limit),two=(value:number)=>String(value).padStart(2,"0"),child=spawn("/usr/bin/find",["-x",path,"-newermt",`${at.getFullYear()}-${two(at.getMonth()+1)}-${two(at.getDate())} ${two(at.getHours())}:${two(at.getMinutes())}:${two(at.getSeconds())}`,"-print","-quit"],{stdio:["ignore","pipe","pipe"]});let out="",problem="";child.stdout!.on("data",chunk=>{out+=chunk;});child.stderr!.on("data",chunk=>{problem+=chunk;});child.on("close",code=>done(out.trim()!==""?"a write inside is younger than 72 h: "+out.trim().slice(-120):code!==0||problem!==""?"unreadable: "+problem.trim().slice(0,160):undefined));});
const order=():string[]=>{try{return readFileSync(join(import.meta.dir,"🗑️generated/overlay-order.txt"),"utf8").split("\n").map(line=>line.trim()).filter(Boolean);}catch{return[];}};
const seen=new Set<string>(),live=stageLiveRootV1(base);let gone=0,brought=0;
const deleting=async(names:readonly string[],label:string)=>{const freeBefore=free(),storeBefore=store(),started=Date.now(),child=spawn(process.execPath,[import.meta.path,"trash",base,rescue.root,...names],{stdio:["ignore","inherit","inherit"]}),ended=new Promise<number|null>(done=>{child.on("close",code=>done(code));});let held=false;
 const watch=setInterval(()=>{const high=loadavg()[0]!>LOAD;if(high){if(!held)say(`deletion paused, load ${loadavg()[0]!.toFixed(0)}`);child.kill("SIGSTOP");held=true;}else if(held){child.kill("SIGCONT");held=false;say(`deletion goes on, load ${loadavg()[0]!.toFixed(0)}`);}},15_000),over=()=>{child.kill("SIGCONT");child.kill("SIGTERM");process.exit(143);};
 process.once("SIGTERM",over);const code=await ended;clearInterval(watch);process.off("SIGTERM",over);if(code!==0){say(`the deletion of ${label} ended with ${code}; the rest stays as trash for the next run`);return;}
 const row=free()-freeBefore+(store()-storeBefore||0);brought+=row;gone++;say(`DELETED ${label} in ${Math.round((Date.now()-started)/1000)} s: free ${freeBefore.toFixed(2)} -> ${free().toFixed(2)}, store ${storeBefore.toFixed(2)} -> ${store().toFixed(2)}, together ${row>=0?"+":""}${row.toFixed(2)} GiB; ${gone} gone, sum ${brought.toFixed(2)}`);};
const comparing=async():Promise<Readonly<{names:readonly string[];label:string}>|undefined>=>{
 while(Date.now()<end){
  await calm();
  if(landOverlayBaseLockedV1(base,alive)){say("stopped, a landing holds the base");return undefined;}
  const now=Date.now(),remover=await stageRemoverV1({folder:base,nowMs:now,rescue,write:(line:string)=>say(line.split(" / ")[0]!)}),rows=readdirSync(base).filter(stageFolderV1).map(name=>({name,used:remover.usedAt(name) as number})).sort((a,b)=>a.used-b.used),old=rows.slice(0,Math.max(0,rows.length-keep)).filter(row=>now-row.used>limit&&!seen.has(row.name)),wanted=order(),row=wanted.map(name=>old.find(item=>item.name===name)).find(item=>item!==undefined)??old[0];
  if(row===undefined){say("no further overlay is due");return undefined;}
  seen.add(row.name);
  const path=join(base,row.name),until=stageDeferredUntilV1(stageDeferralFileV1(rescue.root,path),stageRefreshedV1(path),now);
  if(until!==undefined){say(`kept ${row.name}: not compared again before ${new Date(until).toTimeString().slice(0,8)} tomorrow`);continue;}
  const guard=async()=>{const opened=await remoteCleanOpenedV1()();return opened===null?"open files cannot be listed":holdersBelowV1(opened,path).length>0?"open":remover.owners.has(stageLabelV1(row.name))?"session":remover.mounted(row.name)?"mount":cacheStageLockHeldV1(path+".lock")?"lock":undefined;};
  const started=Date.now(),reason=await guard()??await youngInside(path)??await guard();
  if(reason!==undefined){say(`kept ${row.name}: ${reason}`);continue;}
  if(mode==="dry"){say(`would go: ${row.name}, ${((now-row.used)/HOUR).toFixed(1)} h`);continue;}
  let rescued:object|null=null;
  const result=await releaseStageOverlayV1(path,row.used,{live,staged:remover.staged(row.name),signal,recorded,limits:{milliseconds:45*60_000,files:700_000,bytes:8*GiB},
   rescue:async(found:{files:readonly {kind:never}[];links:readonly unknown[]})=>{const outcome=await rescueStageFilesV1(path,found,rescue,signal,live,now);if("folder" in outcome)rescued={folder:outcome.folder,files:found.files.length,links:found.links.length,reasons:stageReasonsV1(found.files)};return outcome;},
   record:(compared:number)=>remover.record(row.name,"removing","older than the bound",rescued,compared)}).catch((error:Error)=>({outcome:"failed",message:error.message}));
  if(result.outcome!=="detached"){remover.record(row.name,"refused",result.reason??result.outcome,null,result.compared??null);say(`kept ${row.name}: ${result.outcome} ${result.message??""}`);continue;}
  say(`compared ${row.name} in ${Math.round((Date.now()-started)/1000)} s, saved ${(rescued as {files?:number}|null)?.files??0} files`);
  return{names:result.trash.map((item:string)=>item.slice(base.length+1)),label:row.name};
 }
 return undefined;
};
try{
 say(`free ${free().toFixed(2)} GiB, store ${store().toFixed(2)} GiB, load ${loadavg()[0]!.toFixed(0)}`);
 let deletion:Promise<void>=Promise.resolve();
 const left=stageTrashV1(base).filter((name:string)=>/^\.gc-[0-9a-f]{6}$/u.test(name));
 if(mode==="run"&&left.length)deletion=deleting(left,"left over from the run before: "+left.join(" "));
 for(let count=0;count<most&&Date.now()<end;count++){
  const next=await comparing();
  await deletion;
  if(next===undefined)break;
  deletion=deleting(next.names,next.label);
  if(process.env.OVERLAY_SINGLE==="1")await deletion;
  if(gone>=5&&brought<1){say("stopped: the first five brought less than 1 GiB");break;}
  if(free()>=GOAL){say(`stopped: ${GOAL} GiB are free`);break;}
 }
 await deletion;say(`END free ${free().toFixed(2)} GiB, store ${store().toFixed(2)} GiB, ${gone} gone, together ${brought.toFixed(2)} GiB`);
}finally{git.stdin!.end();release();}
