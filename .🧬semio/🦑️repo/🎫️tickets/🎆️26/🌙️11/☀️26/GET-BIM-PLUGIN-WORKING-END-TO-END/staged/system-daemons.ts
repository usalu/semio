import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import {withDeadline} from "../../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 🩻️ Which system daemons are watched, their runaway footprint, the read interval, the `top` command and the non-interactive restart.
 * @see ./🧬️schema/🔣️.json */
export const SYSTEM_DAEMON_POLICY_V1=schema.definitions.Policy.const;
const P=SYSTEM_DAEMON_POLICY_V1,M=schema.definitions.Messages.const;

/** 🪪️ One process as `top` reports it (schema `Daemon`). */
export type SystemDaemonV1=Readonly<{pid:number;megabytes:number;name:string}>;
/** 🗣️ The languages of the daemon lines. */
export type SystemDaemonLanguageV1="en"|"de";

const UNITS:Readonly<Record<string,number>>={B:1/1048576,K:1/1024,M:1,G:1024,T:1048576};
const ROW=/^(\d+)\s+(\d+(?:\.\d+)?)([BKMGT])[+-]?\s+(\S.*?)\s*$/u,HEADER=/^PID\s+MEM\s+COMMAND\b/u;

/** 📜️ Reads the rows of `top -stats pid,mem,command`: every line below the header whose memory carries a unit, the footprint in whole megabytes rounded down.
 * @see https://ss64.com/mac/top.html */
export function parseTopFootprintsV1(text:string):readonly SystemDaemonV1[]{
 const rows:SystemDaemonV1[]=[];let seen=false;
 for(const line of text.split(/\r?\n/u)){
  if(!seen){seen=HEADER.test(line.trim());continue;}
  const match=ROW.exec(line.trim());
  if(match!==null&&Number(match[1])>0)rows.push(Object.freeze({pid:Number(match[1]),megabytes:Math.floor(Number(match[2])*UNITS[match[3]!]!),name:match[4]!}));
 }
 return Object.freeze(rows);
}

/** 🚨️ The watched daemons at or above the runaway footprint, largest first, ties by pid. */
export function runawaySystemDaemonsV1(rows:readonly SystemDaemonV1[],policy:Pick<typeof P,"daemons"|"runawayMegabytes">=P):readonly SystemDaemonV1[]{
 return Object.freeze(rows.filter(row=>(policy.daemons as readonly string[]).includes(row.name)&&row.megabytes>=policy.runawayMegabytes).sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid));
}

/** 🧾️ The restart command of one daemon as an administrator types it. */
export const systemDaemonRestartCommandV1=(name:string):string=>["sudo","killall",name].join(" ");

/** 💬️ One daemon line in one language. */
export function formatSystemDaemonV1(language:SystemDaemonLanguageV1,key:keyof typeof M,daemon:SystemDaemonV1):string{
 const values:Readonly<Record<string,string>>={name:daemon.name,pid:String(daemon.pid),megabytes:String(daemon.megabytes),command:systemDaemonRestartCommandV1(daemon.name)};
 return M[key][language].replace(/\{([a-z]+)\}/gu,(_,name:string)=>values[name]??"");
}

/** 📭️ One footprint read: the rows, or why there are none (the command, its exit code and the first line it wrote to standard error). */
export type SystemDaemonReadV1=Readonly<{rows:readonly SystemDaemonV1[]}>|Readonly<{error:string}>;
/** 🔌️ How the warden reaches the daemons: one footprint read of every large process and one non-interactive restart (whether it succeeded). */
export type SystemDaemonPortV1=Readonly<{read:(signal?:AbortSignal)=>Promise<SystemDaemonReadV1>;restart:(name:string,signal?:AbortSignal)=>Promise<boolean>}>;

const run=(command:readonly string[],signal?:AbortSignal):Promise<Readonly<{code:number;text:string;error:string}>>=>withDeadline(P.timeoutMilliseconds,signal,async bounded=>{
 bounded.throwIfAborted();
 const child=Bun.spawn([...command],{stdout:"pipe",stderr:"pipe",stdin:"ignore",signal:bounded});
 const [text,error,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 return {code,text,error:error.split("\n").find(line=>line.trim()!=="")?.trim().slice(0,200)??""};
});

/** 🏁️ The port of the running machine: on the platforms of the policy `top` and `sudo -n killall`; elsewhere `null`. */
export function systemDaemonPortV1(platform:NodeJS.Platform=process.platform):SystemDaemonPortV1|null{
 if(!(P.platforms as readonly string[]).includes(platform))return null;
 return Object.freeze({
  read:async signal=>{try{const result=await run(P.top,signal);return result.code===0?{rows:parseTopFootprintsV1(result.text)}:{error:`${P.top[0]} exit ${result.code}: ${result.error}`};}catch(error){return {error:`${P.top[0]}: ${String((error as Error)?.message??error).split("\n")[0]}`};}},
  restart:async(name,signal)=>{if(!(P.daemons as readonly string[]).includes(name))return false;try{return (await run([...P.restart,name],signal)).code===0;}catch{return false;}}
 });
}

/** 🩺️ One watch over the daemons, kept by the warden across ticks: reads at most once per interval, reports each runaway pid once, restarts a runaway daemon when the warden acts (`act`: not in observe mode) and an administrator allowed it (never twice within the cooldown), otherwise reports the command once per daemon. `latest` is what the warden state shows. */
export function createSystemDaemonWatchV1(port:SystemDaemonPortV1,write:(line:string)=>void,act:()=>boolean=()=>true,policy:typeof P=P):Readonly<{tick:(nowMs:number,signal?:AbortSignal)=>Promise<void>;latest:()=>readonly SystemDaemonV1[];refused:(name:string)=>boolean}>{
 let next=0,latest:readonly SystemDaemonV1[]=[],running=false;
 const reported=new Set<number>(),refused=new Set<string>(),restarted=new Map<string,number>();let failed="";
 const say=(key:keyof typeof M,daemon:SystemDaemonV1):void=>{for(const language of["en","de"] as const)write(formatSystemDaemonV1(language,key,daemon));};
 return Object.freeze({
  latest:()=>latest,
  refused:name=>refused.has(name),
  tick:async(nowMs,signal)=>{
   if(running||nowMs<next)return;
   running=true;next=nowMs+policy.intervalMilliseconds;
   try{
    const read=await port.read(signal);
    if("error" in read){if(read.error!==failed){failed=read.error;for(const language of["en","de"] as const)write(M.unreadable[language].replace("{error}",read.error));}return;}
    failed="";latest=runawaySystemDaemonsV1(read.rows,policy);
    for(const pid of[...reported])if(!latest.some(daemon=>daemon.pid===pid))reported.delete(pid);
    for(const daemon of latest){
     if(nowMs-(restarted.get(daemon.name)??-Infinity)<policy.restartCooldownMilliseconds)continue;
     if(act()&&await port.restart(daemon.name,signal)){restarted.set(daemon.name,nowMs);refused.delete(daemon.name);say("restarted",daemon);continue;}
     if(!reported.has(daemon.pid)){reported.add(daemon.pid);say("runaway",daemon);}
     if(act()&&!refused.has(daemon.name)){refused.add(daemon.name);say("refused",daemon);}
    }
   }finally{running=false;}
  }
 });
}
