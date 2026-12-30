import{spawn}from"node:child_process";
import{FleetCollectCasBusyV1,type FleetCollectClassOutcomeV1,type FleetCollectCollectorV1}from"../🟦️.ts";

/** 🧒️ What one isolated collection is told: the class, whether it only estimates, and where the real collectors of this machine live (the root of the workspace, or the cache host CAS root). */
export type IsolatedCollectSpecV1=Readonly<{class:string;dryRun:boolean;unattended?:boolean;root:string;cacheHostCasRoot?:string;home?:string}>;
/** 🧒️ One line of the child's answer: a report line, a progress beat, the outcome or the failure (a busy CAS keeps its lock observation). */
export type IsolatedCollectLineV1=Readonly<{report:string}|{advance:true}|{outcome:FleetCollectClassOutcomeV1}|{error:string;busy?:Readonly<{pid:number;beatMs:number;role?:string}>|true}>;

/** 🧒️ The collector of one class that runs each request in a fresh child process of the current code: the child imports the collectors from the checkout when it starts, so a long-lived host (the readiness role, the cache role) never runs collector code from the day it started. The signal ends the child (SIGTERM); the child's report lines and beats reach the host as they happen, its outcome or failure as the answer of the class.
 * @see ./🧪️tests/🟦️.ts */
export function isolatedFleetCollectorV1(input:Readonly<{spec:Omit<IsolatedCollectSpecV1,"dryRun"|"unattended">;entry:string;environment:NodeJS.ProcessEnv;program?:string}>):FleetCollectCollectorV1{
 return({dryRun,unattended,signal,report,advance})=>new Promise((resolve,reject)=>{
  signal.throwIfAborted();
  const child=spawn(input.program??process.execPath,[input.entry,JSON.stringify({...input.spec,dryRun,...unattended===true?{unattended}:{}})],{env:{...process.env,...input.environment},stdio:["ignore","pipe","inherit"],windowsHide:true});
  let pending="",answer:FleetCollectClassOutcomeV1|undefined,failure:Error|undefined,spawnFailure:Error|undefined;
  const stop=():void=>{child.kill("SIGTERM");};
  signal.addEventListener("abort",stop,{once:true});if(signal.aborted)stop();
  const take=(text:string):void=>{
   let line:IsolatedCollectLineV1;
   try{line=JSON.parse(text) as IsolatedCollectLineV1;}catch{return;}
   if("report" in line)report(line.report);
   else if("advance" in line)advance();
   else if("outcome" in line)answer=line.outcome;
   else if("error" in line){
    failure=line.busy===undefined?new Error(line.error):new FleetCollectCasBusyV1(line.busy===true?undefined:line.busy);
   }
  };
  child.stdout.on("data",(chunk:Buffer)=>{pending+=chunk.toString("utf8");let at=pending.indexOf("\n");while(at>=0){take(pending.slice(0,at));pending=pending.slice(at+1);at=pending.indexOf("\n");}});
  child.on("error",error=>{spawnFailure=error;});
  child.on("close",code=>{
   signal.removeEventListener("abort",stop);if(pending!=="")take(pending);
   if(signal.aborted)reject(signal.reason instanceof Error?signal.reason:new Error("collection cancelled / Sammlung abgebrochen"));
   else if(spawnFailure!==undefined)reject(spawnFailure);
   else if(failure!==undefined)reject(failure);
   else if(code===0&&answer!==undefined)resolve(answer);
   else reject(new Error(`the collection child ended with ${code} without an answer or a successful exit / das Sammlungs-Kind endete mit ${code} ohne Antwort oder erfolgreichen Abschluss`));
  });
 });
}

/** 🧒️ The child's main: reads its spec from the argument, runs the real collector of its class from the current code and answers one JSON line per event on stdout. */
export async function runIsolatedFleetCollectChildV1(spec:IsolatedCollectSpecV1,collectors:Readonly<Record<string,FleetCollectCollectorV1|undefined>>,write:(line:IsolatedCollectLineV1)=>void,signal:AbortSignal):Promise<number>{
 const collector=collectors[spec.class];
 if(collector===undefined){write({error:`unknown class ${spec.class} / unbekannte Klasse ${spec.class}`});return 1;}
 try{
  write({outcome:await collector({dryRun:spec.dryRun,...spec.unattended===true?{unattended:true}:{},signal,report:line=>write({report:line}),advance:()=>write({advance:true})})});return 0;
 }catch(error){
  const lock=error instanceof FleetCollectCasBusyV1?error.casLock:undefined;
  write({error:String((error as Error)?.message??error),...lock===undefined?{}:{busy:lock.state==="observed"?{pid:lock.pid,beatMs:lock.beatMs,...lock.role===undefined?{}:{role:lock.role}}:true}});return 1;
 }
}
