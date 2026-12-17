import { spawn } from "node:child_process";
import { closeSync, openSync, readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const processRoot = resolve("🧰️framework/🔨️modules/🏃️process");
const wardenRoot = join(processRoot, "🏗️build/🌡️host-capacity/🛡️warden");
const {hostWardenCodeDigestV1,hostWardenDirectoryV1,readHostWardenStateV1,wardenProcessStartV1} = await import(join(wardenRoot, "🔁️loop/🟦️.ts"));
const {sendRecordedSignalV1} = await import(join(processRoot, "🪓️termination/🟦️.ts"));
const previous = Number(process.argv[2]);
const directory = hostWardenDirectoryV1();
const lock = () => JSON.parse(readFileSync(join(directory, "lock.json"), "utf8"));
const state = readHostWardenStateV1();
const owner = lock();
if (!Number.isInteger(previous) || previous<2 || state?.pid!==previous || state.mode!=="enforce" || state.level!=="calm" || owner.pid!==previous || !owner.start || wardenProcessStartV1(previous,process.platform)!==owner.start) throw Error("A current calm warden with the expected identity is required");
const code = hostWardenCodeDigestV1();
if (state.code===code) {console.log(JSON.stringify({alreadyActive:previous,code}));process.exit(0);}

const log = openSync(join(directory,"warden.log"),"a");
const candidate = spawn(process.execPath,[join(wardenRoot,"⌨️main/🟦️.ts"),"--handover",String(previous),"--ready-fd","3"],{detached:true,stdio:["ignore",log,log,"pipe"]});
closeSync(log);
const pipe = candidate.stdio[3];
let retiring = false;
try {
 const ready = await new Promise<{pid:number;code:string}>((accept,reject)=>{
  if (!pipe || !("on" in pipe)) {reject(Error("Candidate readiness pipe required"));return;}
  const timer = setTimeout(()=>reject(Error("Candidate did not acknowledge readiness")),5000);
  const finish = (error?:unknown,row?:{pid:number;code:string})=>{clearTimeout(timer);if(error!==undefined)reject(error);else accept(row!);};
  let buffer="";
  candidate.once("error",finish);
  candidate.once("exit",()=>finish(Error("Candidate exited before readiness")));
  pipe.on("data",(chunk:Buffer)=>{buffer+=chunk.toString("utf8");if(buffer.length>256)return finish(Error("Unbounded candidate acknowledgment"));if(!buffer.includes("\n"))return;try{finish(undefined,JSON.parse(buffer.slice(0,buffer.indexOf("\n"))));}catch(error){finish(error);}});
 });
 const current = lock();
 if (ready.pid!==candidate.pid || ready.code!==code || candidate.exitCode!==null || candidate.signalCode!==null || code!==hostWardenCodeDigestV1() || current.pid!==previous || current.start!==owner.start || wardenProcessStartV1(previous,process.platform)!==owner.start || readHostWardenStateV1()?.level!=="calm") throw Error("Verified warden custody changed before handover");
 retiring=sendRecordedSignalV1(previous,"SIGTERM","Ready warden successor acknowledged before retiring its previous holder");
 if(!retiring)throw Error("The previous holder did not accept the retirement signal");
 const deadline=Date.now()+15000;
 while(Date.now()<deadline){const currentState=readHostWardenStateV1();if(currentState?.pid===ready.pid&&currentState.code===code&&currentState.mode==="enforce"){console.log(JSON.stringify({previous,pid:ready.pid,code,level:currentState.level}));break;}await sleep(250);}
 if(readHostWardenStateV1()?.pid!==ready.pid)throw Error("The acknowledged candidate has not published an enforcement sample");
} finally {
 if(!retiring)candidate.kill("SIGTERM");
 if(pipe&&"destroy" in pipe)pipe.destroy();
 candidate.unref();
}
