import{spawn}from"node:child_process";
import type{FleetCollectClassOutcomeV1}from"../🟦️.ts";
import{FLEET_COLLECT_POLICY_V1 as P}from"../🟦️.ts";

/** 🔌️ What the promotion of the implementation needs from the machine: the `repo` binary of the worker and the start of one child that ends with its exit code and the tail of its output. */
export interface ImplementationPortsV1{
 repo():string|undefined;
 errors?():readonly Readonly<{key:string;message:string}>[]|undefined;
 replica?():Readonly<{incoming:number;failures:readonly Readonly<{kind:string;count:number}>[]}>|undefined;
 start(program:string,args:readonly string[],environment:NodeJS.ProcessEnv,signal:AbortSignal,maximumMilliseconds?:number):Promise<Readonly<{code:number|null;tail:string}>>;
}

const PROGRESS=/^\[(?:implementation\] (?:Promoting the live tree|Waiting for the promotion|Promoted the sealed snapshot|The pointer moved while the candidate [^;]*(?:; (?:the files the peer changed are already in it .*committed behind the peer's snapshot|that snapshot is the result and nothing is moved|the tested candidate is newer and is committed behind it)))|capacity\])/u;

/** 🔎️ The words of the promotion about why it ended, out of the tail of its output: the progress lines the promoter prints per entry (promoting, waiting, promoted, capacity) and the notices of a pointer that moved but was resolved (committed behind the peer, adopted, superseded) are left out, and the lines that remain are joined newest first, because the decisive refusal is printed last and a failure keeps only the first characters of its words (an earlier version showed m19 only the resolved-move notice); the whole tail when nothing else is left.
 * @see ./🧪️tests/🟦️.ts */
export function promotionReasonV1(tail:string):string{
 const rows=tail.split(/\r?\n/u).map(line=>line.trim()).filter(line=>line!==""&&!PROGRESS.test(line)).reverse(),reason=(rows.length===0?[tail.trim()]:rows).join(" | ");
 return reason.length>P.implementation.reasonCharacters?"…"+reason.slice(-P.implementation.reasonCharacters):reason;
}

/** 🚀️ Starts the worker's own `repo` with the promote mode of the sealed implementation, so the live tree the replica brought becomes the implementation every later command of the worker runs once it passes the self-check of the promotion (the candidate is staged, tested and only then committed; a refusal moves no pointer and fails the class with the promoter's own words). A dry run only answers whether a binary is there. A readiness supervisor that never lands cannot reach a newer implementation any other way than the aged promotion; this is the signed, requested way.
 * @see ../../🏛️sealed/🚦️trampoline/🟦️.ts the promote mode, ../../🏛️sealed/🔣️.json `promotion.agedMilliseconds`, ../🧪️tests/🚀️implementation/🟦️.ts */
export async function collectImplementationV1(root:string,ports:ImplementationPortsV1,input:Readonly<{dryRun:boolean;signal:AbortSignal;report(line:string):void;environment:NodeJS.ProcessEnv}>):Promise<FleetCollectClassOutcomeV1>{
 const repo=ports.repo();
 if(repo===undefined)throw Error("no repo binary on this worker / kein repo-Programm auf diesem Worker");
 if(input.dryRun){input.report(`would run ${repo} ${P.implementation.arguments.join(" ")} in ${P.implementation.mode} mode`);return{bytes:0};}
 const environment={...input.environment,[P.implementation.variable]:P.implementation.mode,SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en"};
 const done=await ports.start(repo,P.implementation.arguments,environment,input.signal);
 input.report(done.tail);
 if(done.code!==0)throw Error(`promotion ended with ${done.code}: ${promotionReasonV1(done.tail)}`);
 const spoken=done.tail.split("\n").map(line=>line.split(" / ")[0]!.trim()).filter(line=>/promoted|Promoted|sealed snapshot|Sealed snapshot|not promoted/.test(line)).slice(-4);
 const lag=ports.replica?.(),behind=lag!==undefined&&(lag.incoming>0||lag.failures.length>0)?[`replica applies none of ${lag.incoming} queued events, failures: ${lag.failures.map(row=>`${row.kind} x${row.count}`).join(", ")||"none"}: the live tree of this worker is behind, so the promotion has nothing new`]:[];
 const words=behind.length===0?[]:(ports.errors?.()??[]).slice(0,8).map(row=>`${row.key.slice(0,120)}: ${row.message.slice(0,240)}`);
 const rows=[...spoken.map(line=>({path:line,bytes:0,reason:"promotion-output"})),...behind.map(line=>({path:line,bytes:0,reason:"replica-behind"})),...words.map(line=>({path:line,bytes:0,reason:"replica-error"}))];
 return{bytes:0,kept:[...spoken.length===0?[]:[{reason:"promotion-output",count:spoken.length,bytes:0}],...behind.length===0?[]:[{reason:"replica-behind",count:behind.length,bytes:0}],...words.length===0?[]:[{reason:"replica-error",count:words.length,bytes:0}]],keptItems:rows};
}

/** 🏭️ The real ports: the binary the caller found and a child that is killed with the signal. */
export const realImplementationPortsV1=(repo:()=>string|undefined,root:string):ImplementationPortsV1=>Object.freeze<ImplementationPortsV1>({
 repo,
 start:(program,args,environment,signal,maximumMilliseconds=P.implementation.maximumMilliseconds)=>new Promise(done=>{
  let tail="";
  const deadline=AbortSignal.timeout(maximumMilliseconds),stop=AbortSignal.any([signal,deadline]);
  const child=spawn(program,[...args],{cwd:root,env:environment,windowsHide:true,stdio:["ignore","pipe","pipe"],signal:stop});
  const take=(chunk:Buffer)=>{tail=(tail+chunk.toString("utf8")).slice(-200000);};
  child.stdout.on("data",take);child.stderr.on("data",take);
  child.on("error",error=>{tail+=String(error.message);});
  child.on("close",code=>done({code:stop.aborted?null:code,tail}));
 }),
});
