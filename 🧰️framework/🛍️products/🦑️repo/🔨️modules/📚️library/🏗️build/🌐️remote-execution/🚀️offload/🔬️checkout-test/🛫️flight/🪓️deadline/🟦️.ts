import {spawn} from "node:child_process";
import {PROMOTION_CAUSE_POLICY_V1} from "../../🩺️cause/🟦️.ts";
import {terminateOwnedProcessTree} from "../../../../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";

export type BoundedPromotionV1=Readonly<{code:number|null;expired:boolean;output:string;failure?:string}>;

/** 🪓️ Runs a promotion command in its own process group and always settles. The answer is the exit of the command itself; a descendant that keeps its pipes open gets `graceMilliseconds` and is then ended with the group. A command still running after `limitMilliseconds`, or an aborted `signal`, ends the whole process tree with `SIGKILL` (`expired` for the limit).
 * @see ../../🍽️serves/🧬️schema/🔣️.json `promotionLimitMilliseconds` */
export function runBoundedPromotionV1(input:Readonly<{command:string;args:readonly string[];cwd:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal;limitMilliseconds:number;graceMilliseconds:number}>):Promise<BoundedPromotionV1>{
 return new Promise(accept=>{
  if(input.signal.aborted){accept({code:null,expired:false,output:"",failure:"cancelled"});return;}
  const child=spawn(input.command,[...input.args],{cwd:input.cwd,env:input.environment as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",windowsHide:true});
  let stdout="",stderr="",code:number|null=null,expired=false,settled=false,drain:ReturnType<typeof setTimeout>|undefined;
  const end=():void=>{if(child.pid===undefined)return;terminateOwnedProcessTree(child.pid);if(process.platform!=="win32")try{process.kill(-child.pid,"SIGKILL");}catch{}};
  const finish=(failure?:string):void=>{
   if(settled)return;settled=true;
   clearTimeout(limit);clearTimeout(drain);input.signal.removeEventListener("abort",stop);child.stdout?.destroy();child.stderr?.destroy();child.unref();
   accept({code,expired,output:[stdout,stderr].join("\n").trim(),...failure===undefined?{}:{failure}});
  };
  const stop=():void=>{end();finish("cancelled");},limit=setTimeout(()=>{expired=true;end();finish();},input.limitMilliseconds);
  input.signal.addEventListener("abort",stop,{once:true});
  child.stdout?.on("data",(bytes:Buffer)=>{stdout=(stdout+bytes.toString("utf8")).slice(-PROMOTION_CAUSE_POLICY_V1.tailCharacters);});
  child.stderr?.on("data",(bytes:Buffer)=>{stderr=(stderr+bytes.toString("utf8")).slice(-PROMOTION_CAUSE_POLICY_V1.tailCharacters);});
  child.once("error",error=>finish(String(error.message)));
  child.once("exit",status=>{code=status;drain=setTimeout(()=>{end();finish();},input.graceMilliseconds);});
  child.once("close",()=>finish());
 });
}
