/** 🔇️ Runs the journal host of a checkout with its real shared watcher over a private folder, freezes that watcher, and shows whether the service notices, and whether the next service hears again. Usage: bun deaf-real.ts <checkout or overlay> <watcher binary> [keep-frozen] */
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,realpathSync} from "node:fs";import {join} from "node:path";import {tmpdir} from "node:os";import {execFileSync} from "node:child_process";
const [base,binary]=[process.argv[2]!,process.argv[3]!],R=join(base,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident"),C=join(base,"🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes");
const {runChangeJournalHostV1,requestChangeJournalV1}=await import(R+"/📜️journal/🟦️.ts"),{createWatchSupervisorV1}=await import(R+"/🔭️watch/🟨️.mjs"),{createWatchHubV1}=await import(R+"/🔭️watch/🌐️hub/🟨️.mjs"),{POLICY_V1}=await import(R+"/📨️protocol/🎚️policy/🟨️.mjs");
const {CHANGE_JOURNAL_POLICY_V1}=await import(C+"/🟦️.ts"),{createChangeJournalClientV1}=await import(C+"/🧭️client/🟦️.ts");
const box=realpathSync(mkdtempSync(join(tmpdir(),"deaf-"))),root=join(box,"w"),directory=join(box,"j"),hostDirectory=join(box,"h");mkdirSync(root);
const policy={...CHANGE_JOURNAL_POLICY_V1,deafProbeMilliseconds:1500,fenceTimeoutMilliseconds:2500,startTimeoutMilliseconds:4000},t0=Date.now(),say=(...a:unknown[])=>console.log(((Date.now()-t0)/1000).toFixed(1)+"s",...a);
let hub:any;const createSupervisor=(o:any)=>{hub??=createWatchHubV1({binary:o.binary});return createWatchSupervisorV1({...o,spawnProcess:hub.spawnProcess});};
const host=await runChangeJournalHostV1({directory:hostDirectory,fence:".fence",exclude:{rooted:[".git"],names:[]},binary,watcherPolicy:POLICY_V1,createSupervisor,policy,residentBytes:()=>0,log:(k:string,d:string)=>say("log",k,String(d).slice(0,120))} as any);
const start=async()=>{requestChangeJournalV1(hostDirectory,{root,directory});await Bun.sleep(1500);};
const client=createChangeJournalClientV1({directory,root,policy,environment:{},start});
const kids=()=>execFileSync("/bin/ps",["-Ao","pid=,ppid=,comm="],{encoding:"utf8"}).split("\n").map(l=>l.trim().split(/\s+/u)).filter(r=>r[1]===String(process.pid)&&r[2]?.includes("repo-watch")).map(r=>Number(r[0]));
const ask=async(n:string)=>say(n,JSON.stringify(await client.cursor()),"watchers",kids());
try{
 await ask("healthy");const [pid]=kids();process.kill(pid!,"SIGSTOP");say("froze own watcher",pid);
 await ask("frozen");for(let n=0;n<14&&host.services.size>0;n++)await Bun.sleep(500);say("services after the self-check",host.services.size);
 await ask("next client 1");await ask("next client 2");
}finally{for(const pid of kids())process.kill(pid,"SIGCONT");await host.stop("done");await hub?.stop();rmSync(box,{recursive:true,force:true});say("ended, watchers left",kids());}
process.exit(0);
