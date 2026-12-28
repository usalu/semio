import {spawn} from "node:child_process";
import {PROMOTION_CAUSE_POLICY_V1} from "../../🩺️cause/🟦️.ts";
import {createPromotionWatchV1,type PromotionExpiryV1} from "../⏱️clock/🟦️.ts";
import {CHECKOUT_SERVES_POLICY_V1,type CheckoutServesWaitingV1} from "../../🍽️serves/🟦️.ts";
import {admissionWaitRelayEnvironmentV1,stripAdmissionWaitRecordsV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {terminateOwnedProcessTree} from "../../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";

export type BoundedPromotionV1=Readonly<{code:number|null;expired:PromotionExpiryV1|null;output:string;waitMilliseconds:number;line:string;failure?:string}>;

/** 🪓️ Runs a promotion command in its own process group and always settles. The answer is the exit of the command itself; a descendant that keeps its pipes open gets `graceMilliseconds` and is then ended with the group. A command that built for `limitMilliseconds` or waited `waitLimitMilliseconds` for memory or a capacity grant (`⏱️clock`; `waiting` tells each wait as it goes), or an aborted `signal`, ends the whole process tree with `SIGKILL` (`expired` names the limit). The command is told to report its admission waits; their records are not part of `output`.
 * @see ../../🍽️serves/🧬️schema/🔣️.json `promotionLimitMilliseconds` `promotionWaitLimitMilliseconds` */
export function runBoundedPromotionV1(input:Readonly<{command:string;args:readonly string[];cwd:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal;limitMilliseconds:number;waitLimitMilliseconds:number;graceMilliseconds:number;waiting?:(value:CheckoutServesWaitingV1|undefined)=>void}>):Promise<BoundedPromotionV1>{
 return new Promise(accept=>{
  if(input.signal.aborted){accept({code:null,expired:null,output:"",waitMilliseconds:0,line:"",failure:"cancelled"});return;}
  const child=spawn(input.command,[...input.args],{cwd:input.cwd,env:admissionWaitRelayEnvironmentV1(input.environment) as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",windowsHide:true});
  let stdout="",stderr="",code:number|null=null,expired:PromotionExpiryV1|null=null,settled=false,drain:ReturnType<typeof setTimeout>|undefined;
  const end=():void=>{if(child.pid===undefined)return;terminateOwnedProcessTree(child.pid);if(process.platform!=="win32")try{process.kill(-child.pid,"SIGKILL");}catch{}};
  const finish=(failure?:string):void=>{
   if(settled)return;settled=true;
   watch.close();clearTimeout(drain);input.signal.removeEventListener("abort",stop);child.stdout?.destroy();child.stderr?.destroy();child.unref();
   const{waitMilliseconds,line}=watch.clock();
   accept({code,expired,output:stripAdmissionWaitRecordsV1([stdout,stderr].join("\n")).trim(),waitMilliseconds,line,...failure===undefined?{}:{failure}});
  };
  const stop=():void=>{end();finish("cancelled");},decoder=new TextDecoder(),watch=createPromotionWatchV1({limits:{buildMilliseconds:input.limitMilliseconds,waitMilliseconds:input.waitLimitMilliseconds},memoryLine:new RegExp(CHECKOUT_SERVES_POLICY_V1.memoryLinePattern,"u"),now:()=>performance.now(),after:(milliseconds,run)=>{const timer=setTimeout(run,milliseconds);return()=>clearTimeout(timer);},expire:by=>{expired=by;end();finish();},...input.waiting===undefined?{}:{waiting:input.waiting}});
  input.signal.addEventListener("abort",stop,{once:true});
  child.stdout?.on("data",(bytes:Buffer)=>{stdout=(stdout+bytes.toString("utf8")).slice(-PROMOTION_CAUSE_POLICY_V1.tailCharacters);});
  child.stderr?.on("data",(bytes:Buffer)=>{const text=decoder.decode(bytes,{stream:true});watch.feed(text);stderr=(stderr+text).slice(-PROMOTION_CAUSE_POLICY_V1.tailCharacters);});
  child.once("error",error=>finish(String(error.message)));
  child.once("exit",status=>{code=status;drain=setTimeout(()=>{end();finish();},input.graceMilliseconds);});
  child.once("close",()=>finish());
 });
}
