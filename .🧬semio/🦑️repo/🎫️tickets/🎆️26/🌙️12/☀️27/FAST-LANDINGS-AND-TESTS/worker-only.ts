/** 🛰️ Runs tests, a type check or a one-crate Cargo check of a stage on open workers and never on the hub: no overlay, no hub slot. Started by `worker-only.sh`, which holds the usage and the exit codes. */
import {Database} from "bun:sqlite";
import {appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync} from "node:fs";
import {homedir} from "node:os";
import {isAbsolute,join} from "node:path";
const R="/Users/ueli/Documents/semio",B=join(R,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),C=join(B,"🌐️remote-execution/🚀️offload/🔬️checkout-test"),H=join(homedir(),".local/share/semio"),O="/Users/Shared/semio-store/v1/origins";
const EXIT={green:0,red:1,usage:2,unusable:3,empty:4,banned:5,none:75} as const,LIMIT={together:Number(process.env.WORKER_ONLY_TOGETHER??6),mine:Number(process.env.WORKER_ONLY_MINE??2),waitMinutes:Number(process.env.WORKER_ONLY_MINUTES??60),pauseMilliseconds:20_000,faults:3,attestMinutes:30,queueMilliseconds:process.env.WORKER_ONLY_ORIGIN?Number(process.env.WORKER_ONLY_QUEUE_SECONDS??55)*1000:240_000} as const,ONLY=process.env.WORKER_ONLY_ORIGIN;
/** 🎯️ `WORKER_ONLY_ORIGIN` names the one machine of a trial: no other is asked, one request, at most a minute in the queue. */
if(ONLY!==undefined&&!/^g1-m\d+$/u.test(ONLY)){console.log("WORKER_ONLY_ORIGIN names no worker");process.exit(2);}
/** ✂️ The end of an output, and a line that says so when its beginning is missing. */
const lastV1=(text:string):string=>text.length>6000?`… CUT, ${text.length-6000} characters before this\n${text.slice(-6000)}`:text;
const begin=Date.now(),say=(line:string):void=>console.log(`${new Date().toTimeString().slice(0,8)} ${line}`);
const [kind,stage,...paths]=process.argv.slice(2);
if(!["test","typecheck","cargo"].includes(kind!)||!stage||!paths.length)process.exit(EXIT.usage);
const [{landChangesetV1},{landTestRowsV1,landBannedOnWorkerV1},{offloadCheckoutTestV1,checkoutTestMemoRootV1},{fleetCheckoutReplicaV1},budgets]=await Promise.all([import(join(B,"🚉️land/🟦️.ts")),import(join(B,"🚉️land/🔬️gates/🟦️.ts")),import(join(C,"🔌️client/🟦️.ts")),import(join(C,"🧭️replica/🟦️.ts")),import(join(R,"🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts"))]);
type Changeset=Readonly<{entries:readonly {path:string;op:string;base?:string;after?:string}[];bytes:ReadonlyMap<string,Uint8Array>}>;
const read=(name:string):Changeset=>landChangesetV1(isAbsolute(name)?name:join(H,name)),changeset=stage==="live"?undefined:read(stage),probe=():Changeset=>read("check-worker-probe-stage");
const replica=fleetCheckoutReplicaV1(R),stop=new AbortController(),json=(file:string):any=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
for(const name of ["SIGINT","SIGTERM","SIGHUP"] as const)process.once(name,()=>stop.abort());

/** 🤝️ The places of all sessions together: `LIMIT.together` jobs in the scheduler or on workers, `LIMIT.mine` of them per call. */
mkdirSync(join(H,"worker-only-line"),{recursive:true});
const line=new Database(join(H,"worker-only-line/claims.sqlite"));line.exec("PRAGMA busy_timeout=5000;CREATE TABLE IF NOT EXISTS claims(worker TEXT PRIMARY KEY,pid INTEGER,since INTEGER,what TEXT)");
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as {code?:string}).code==="EPERM";}};
const claim=(worker:string,what:string):boolean=>line.transaction(()=>{
 for(const row of line.query("SELECT worker,pid FROM claims").all() as {worker:string;pid:number}[])if(!alive(row.pid))line.query("DELETE FROM claims WHERE worker=? AND pid=?").run(row.worker,row.pid);
 const rows=line.query("SELECT worker,pid FROM claims").all() as {worker:string;pid:number}[];
 if(rows.length>=LIMIT.together||rows.some(row=>row.worker===worker)||rows.filter(row=>row.pid===process.pid).length>=LIMIT.mine)return false;
 line.query("INSERT INTO claims VALUES(?,?,?,?)").run(worker,process.pid,Date.now(),what.slice(-160));return true;
}).immediate();
const release=(worker:string):void=>{line.query("DELETE FROM claims WHERE worker=? AND pid=?").run(worker,process.pid);};
/** 🧮️ One line per result and per refusal of a worker, for `worker-only-count.py`. */
const count=(row:Readonly<Record<string,unknown>>):void=>{try{appendFileSync(join(H,"worker-only-line/runs.jsonl"),JSON.stringify({atMs:Date.now(),pid:process.pid,kind,stage,...row})+"\n");}catch{}};
process.on("exit",()=>{try{line.query("DELETE FROM claims WHERE pid=?").run(process.pid);}catch{}});

/** 🚪️ The Ready workers that say themselves, not long ago, that they publish what their people change and hold everything the others wrote (`sync`), and that are under no memory pressure. Anything unread or unsaid is no. */
const {readSchedulerDrainsV1,schedulerDrainPathV1}=await import(join(B,"🌐️remote-execution/🗓️scheduler/🚰️drain/🟦️.ts")),closed=(forMs=0):ReadonlySet<string>=>new Set(readSchedulerDrainsV1(schedulerDrainPathV1(R)).rows.filter((row:{untilMs:number})=>row.untilMs>Date.now()+forMs).map((row:{origin:string})=>row.origin));
const open=async():Promise<string[]>=>(await replica?.peers?.(undefined,stop.signal,undefined)??[]).filter((origin:string)=>{
 if(closed().has(origin)||ONLY!==undefined&&origin!==ONLY)return false;
 const attest=json(join(O,origin,"attest.json")),host=json(join(O,origin,"host.json"));
 return /^g1-m\d+$/u.test(origin)&&attest?.publishGround==="ok"&&(attest.sync===true||ONLY!==undefined)&&(attest.queue?.incoming??0)<=20&&Date.now()-attest.wallMs<LIMIT.attestMinutes*60_000&&host?.memory?.pressure==="normal";
});

/** 📌️ The state of the hub at the start, kept for every ask of this run: a worker only has to reach a fixed point, not a moving one. Later texts on the worker are allowed; the bases of the stage are compared by checksum there. */
let cut:unknown;for(let tries=0;cut===undefined&&tries<240&&!stop.signal.aborted;tries++){cut=await replica?.cut(stop.signal).catch(()=>undefined);if(cut===undefined)await Bun.sleep(1000);}
if(cut===undefined){say("RESULT: the hub gave no state of its own replica within its time (240 tries), nothing ran");process.exit(EXIT.none);}

type Done=Readonly<{kind:"done";origin:string;exitCode:number;seconds:number;result:any}>;
/** 🚧️ The machines that must not get the job: every one seen lately that is not open now, but for those whose drain mark holds an hour longer, which the scheduler leaves out by itself. The scheduler takes 16 names; more is no answer, never a shorter list. */
const closedTo=(workers:readonly string[]):readonly string[]=>readdirSync(O).filter(origin=>!workers.includes(origin)&&!closed(ONLY===undefined?3_600_000:0).has(origin)&&Date.now()-(json(join(O,origin,"host.json"))?.atMs??0)<60*60_000).sort();

/** 🔁️ Puts the job into the scheduler's queue once and lets it place the job on an open worker with room. It never asks machine by machine: each refusal lengthens the cool-down of that machine for everybody. */
const ask=async(label:string,gate:"tests"|"typecheck"|"cargo",files:readonly string[],set:Changeset|undefined):Promise<Done|"none"|"fault">=>{
 const until=begin+LIMIT.waitMinutes*60_000,oneUntil=Date.now()+50_000,entries=set?.entries.map(row=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();let faults=0,said="",asked=false;const failed=new Set<string>(),wait=(why:string):void=>{if(why!==said)say(`${label}: waits (${said=why})`);};
 for(const row of set?.entries??[])if(row.after&&set!.bytes.has(row.path))bytes.set(row.after,set!.bytes.get(row.path)!);
 const need=gate==="tests"?budgets.testFileNeedMegabytesV1(budgets.readTestFileBudgetsV1(),files):gate==="cargo"?1536:undefined,budgetSeconds=Number(process.env.WORKER_ONLY_BUDGET_SECONDS)||{tests:900,typecheck:1800,cargo:1500}[gate];
 for(;;){
  const workers=(await open()).filter(worker=>!failed.has(worker)),avoid=closedTo(workers),place=Array.from({length:LIMIT.together},(_,at)=>"place-"+(at+1)).find(name=>claim(name,label));
  if(stop.signal.aborted){if(place!==undefined)release(place);return "none";}
  if(place===undefined)wait(`${LIMIT.together} jobs of all sessions are under way`);
  else if(!workers.length||avoid.length>16){release(place);wait(workers.length?`${avoid.length} machines are closed, the scheduler takes 16 names`:"no worker is open, in sync and ready");}
  else{
   let done=false,where="";
   try{
    say(`${label}: in the scheduler's queue for ${workers.join(" ")}`);said="";asked=true;
    const answer=await offloadCheckoutTestV1({root:R,memoRoot:checkoutTestMemoRootV1(R),environment:{...process.env,SEMIO_WORKSPACE_ROOT:R},file:files[0]!,avoid,queue:true,queueMilliseconds:LIMIT.queueMilliseconds,...need===undefined?{}:{needMegabytes:need},...entries===undefined?{}:{overlay:{value:{entries,gate:{kind:gate,paths:files}},bytes}},cut,budgetSeconds,retryMilliseconds:0,language:"en",signal:AbortSignal.any([stop.signal,AbortSignal.timeout((budgetSeconds+900)*1000+LIMIT.queueMilliseconds)]),onOutput:(piece:string,origin:string)=>{if(origin!==where)say(`${label}: ${origin} answers`);where=origin;for(const row of piece.split("\n"))if(row.trim()!==""&&!row.startsWith("[script]"))say(`  ${origin}> ${row.length>4000?row.slice(0,4000)+` … CUT, ${row.length-4000} more characters`:row}`);},onStage:(name:string)=>{say(`${label}: ${name}`);}});
    if(answer.kind==="done"){if(!avoid.includes(answer.origin))return answer;say(`${label}: ${answer.origin} answered although it is closed, not used`);faults++;}
    else if(answer.kind==="unmet"){failed.add(answer.origin);done=true;say(`${label}: ${answer.origin} lacks ${answer.unmet.map((row:{kind:string;id:string})=>row.kind+" "+row.id).join(", ")}`);}
    else if(["no-idle-machine","no-compatible-worker","queue-timeout","worker-policy","capacity-expired"].includes(answer.reason)){count({refused:answer.worker??"queue",why:answer.reason,detail:answer.detail.slice(0,1200)});if(process.env.WORKER_ONLY_SHOW)say(`  WHY ${answer.detail.slice(0,1500)}`);wait(answer.reason);}
    else if(answer.reason==="cancelled")count({refused:where||"queue",why:"cancelled",detail:answer.detail.slice(0,300)});
    else{faults++;if(answer.worker!==undefined)failed.add(answer.worker);say(`${label}: ${answer.worker??"?"} gave no verdict: ${answer.reason} ${answer.detail.slice(0,700)}`);}
   }catch(error){faults++;say(`${label}: ${String((error as Error)?.message??error).slice(0,300)}`);}finally{release(place);}
   if(faults>=LIMIT.faults)return "fault";
   if(done)continue;
  }
  if(ONLY!==undefined){if(asked)return faults?"fault":"none";if(stop.signal.aborted||Date.now()>oneUntil)return "none";await Bun.sleep(1000);continue;}
  if(stop.signal.aborted||Date.now()+LIMIT.pauseMilliseconds>until)return "none";
  await Bun.sleep(LIMIT.pauseMilliseconds);
 }
};
const codes:number[]=[],none=(label:string,answer:"none"|"fault"):void=>{say(`RESULT ${label}: ${answer==="none"?`no worker took it (waited ${Math.round((Date.now()-begin)/1000)} s in all), nothing ran`:"no usable answer"}`);const code=answer==="none"?EXIT.none:EXIT.unusable;count({code,label,seconds:0,sinceStart:Math.round((Date.now()-begin)/1000)});codes.push(code);};
if(changeset)say(`stage ${stage}: ${changeset.entries.length} files`);
/** 🚦️ `WORKER_ONLY_GO` names a file: everything is loaded first, and the one request goes out when the file appears, at most 25 minutes later. */
if(process.env.WORKER_ONLY_GO){
 const until=Date.now()+25*60_000;say(`READY, waits for ${process.env.WORKER_ONLY_GO}`);
 let shown="";
 while(!existsSync(process.env.WORKER_ONLY_GO)){if(stop.signal.aborted||Date.now()>until){say("no go, nothing was sent");process.exit(EXIT.none);}const seen=(await open()).join(" ")||"none";if(seen!==shown)say(`usable now: ${shown=seen}`);await Bun.sleep(1000);}
 say("go");
}

if(kind==="test"){
 const queue=[...paths];
 await Promise.all(Array.from({length:Math.min(LIMIT.mine,queue.length)},async()=>{for(let file=queue.shift();file!==undefined;file=queue.shift()){
  const label=file.split("🧪️tests/")[0]!.split("/").filter(Boolean).slice(-2).join("/")+"/…/"+file.split("🧪️tests/").at(-1);
  if(landBannedOnWorkerV1(R,R,[file],"en")){say(`RESULT ${label}: BANNED on workers, nothing ran`);codes.push(EXIT.banned);continue;}
  const answer=await ask(label,"tests",[file],changeset);if(typeof answer==="string"){none(label,answer);continue;}
  const rows=answer.result?.files??[],row=rows.find((item:{file:string})=>item.file===file)??rows[0],judged=landTestRowsV1({files:rows}),counts=`${row?.pass??0} passed, ${row?.fail??0} failed, ${row?.skip??0} skipped`;
  const code=row===undefined?EXIT.unusable:judged.failures.length?EXIT.red:judged.notVerified.length||judged.expired.length||answer.exitCode!==0?EXIT.unusable:(row.pass??0)>0?EXIT.green:EXIT.empty;
  say(`RESULT ${label}: ${{0:"GREEN",1:"RED",3:"NOT VERIFIED",4:"NO CASE RAN"}[code]}, exit ${answer.exitCode}, ${counts}, ${answer.origin}, ${answer.seconds} s, stage ${stage}`);
  count({code,label,worker:answer.origin,seconds:answer.seconds,sinceStart:Math.round((Date.now()-begin)/1000)});if(code!==EXIT.green||process.env.WORKER_ONLY_SHOW)console.log(lastV1(((row?.error??"")+"\n"+(row?.tail??"")).trim()));codes.push(code);
 }}));
}else{
 const set=changeset??probe(),gate=kind as "typecheck"|"cargo",answer=await ask(kind!,gate,paths,set);
 if(typeof answer==="string")none(kind!,answer);
 else{
  const text=(done:Done):string=>gate==="cargo"?JSON.stringify(done.result.errors??{},null,1)+"\n"+(done.result.tail??""):done.result.tail??"",errors=(value:string):string[]=>value.split("\n").filter(row=>/\berror\b.*\bTS\d+/u.test(row)).map(row=>row.replace(/[(:]\d+[,:]\d+\)?/u,"").trim());
  let code:number=answer.exitCode===0&&answer.result.exitCode===0?EXIT.green:EXIT.red,note="";
  if(gate==="cargo"&&code===EXIT.green&&!(answer.result.built??[]).length)note=", no crate reported as built";
  if(gate==="typecheck"&&code===EXIT.red&&changeset!==undefined){
   const known=paths.filter(file=>existsSync(join(R,file))),before=known.length?await ask("typecheck of live","typecheck",known,probe()):undefined;
   if(before!==undefined&&typeof before!=="string"){const old=errors(text(before)),fresh=errors(text(answer)).filter(row=>{const at=old.indexOf(row);if(at<0)return true;old.splice(at,1);return false;}),cut=text(answer).length>=5900||text(before).length>=5900,all=errors(text(answer)).length;note=`, ${fresh.length} new, ${all-fresh.length} also on live${cut?", LIST CUT, so not sure":""}`;if(!fresh.length&&all>0&&!cut)code=EXIT.green;for(const row of fresh)console.log("NEW "+row);}
   else note=", live not compared";
  }
  say(`RESULT ${kind}: ${code===EXIT.green?"GREEN":"RED"}, exit ${answer.result.exitCode}${note}, ${answer.origin}, ${answer.seconds} s, stage ${stage}`);count({code,label:kind,worker:answer.origin,seconds:answer.seconds,sinceStart:Math.round((Date.now()-begin)/1000)});if(code!==EXIT.green||process.env.WORKER_ONLY_SHOW)console.log(lastV1(text(answer).trim()));codes.push(code);
 }
}
process.exit([EXIT.red,EXIT.banned,EXIT.empty,EXIT.unusable,EXIT.none].find(code=>codes.includes(code))??EXIT.green);
