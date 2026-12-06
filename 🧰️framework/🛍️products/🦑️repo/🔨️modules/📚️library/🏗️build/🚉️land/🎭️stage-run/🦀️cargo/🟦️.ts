import {spawn} from "node:child_process";
import {withStageOverlayV1,type StageRunPortsV1,type StageRunRequestV1,type StageRunResultV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {refuseStageRunV1,stageRunTextV1} from "../📖️texts/🟦️.ts";

/** 🧿️ The declared Cargo ingress of the stage overlay (`../🧬️schema/🔣️.json`, definition `Cargo`): the program, the stores and configurations of `repo cargo` and the defaults. */
export const STAGE_CARGO_PROTOCOL_V1=Object.freeze({...schema.definitions.Cargo.const});
/** 🪆️ One Cargo ingress call in the overlay: the arguments after `--`, the store and configuration of `repo cargo`, the overlay folder it runs in, the environment, a cancellation signal and a receiver of the output lines as they come. */
export type StageCargoRunV1=Readonly<{overlay:string;arguments:readonly string[];store:string;configuration:string;environment:NodeJS.ProcessEnv;signal?:AbortSignal;line?:(line:string)=>void}>;
/** 🔌️ The seams of the Cargo operations of a stage; tests run plain `cargo` instead of the `repo cargo` ingress. */
export type StageCargoPortsV1=StageRunPortsV1&Readonly<{cargo?:(run:StageCargoRunV1)=>Promise<Readonly<{status:number|null;output:string}>>}>;
/** 🎛️ The Cargo selection of a request: the store and configuration of `repo cargo`. */
export type StageCargoRequestV1=StageRunRequestV1&Readonly<{store?:string;configuration?:string}>;

/** 🫐️ Runs one Cargo command through `repo cargo` (the Cargo ingress, tool registry, capacity gate, progress and cancellation) with the overlay as working folder, so the checkout markers of the overlay select the root; the output lines are forwarded as they arrive. Never touches the stage or the live tree itself. */
export const stageCargoIngressV1:NonNullable<StageCargoPortsV1["cargo"]>=run=>new Promise((finish,fail)=>{
 const child=spawn(process.env.SEMIO_REPO_BINARY??"repo",[STAGE_CARGO_PROTOCOL_V1.program,"--store="+run.store,"--configuration="+run.configuration,"--",...run.arguments],{cwd:run.overlay,env:run.environment,stdio:["ignore","pipe","pipe"],windowsHide:true,...run.signal?{signal:run.signal}:{}});
 let output="",rest="",aborted:Error|undefined;
 const feed=(chunk:Buffer):void=>{const text=String(chunk);output+=text;rest+=text;const parts=rest.split("\n");rest=parts.pop()!;for(const part of parts)run.line?.(part);};
 child.stdout.on("data",feed);child.stderr.on("data",feed);
 child.on("error",error=>{if(run.signal?.aborted)aborted=error;else fail(error);});
 child.on("close",status=>{if(rest)run.line?.(rest);if(aborted)fail(aborted);else finish({status,output});});
});

/** 🪢️ The environment of a Cargo call: the process environment under the one of the request. */
export const stageCargoEnvironmentV1=(request:StageRunRequestV1):NodeJS.ProcessEnv=>({...process.env,...request.environment});

/** 🦀️ `repo stage cargo <stage> [--store=] [--configuration=] -- <cargo args>`: runs the Cargo command against the overlay of the stage (live plus stage) through the Cargo ingress, so a large carve is compiled or measured before `repo land`; the output lines are streamed as progress and the last ones are the result, the exit status of Cargo is the verdict, a cancellation ends the child. The stage and the live tree are never written (Cargo writes only into the overlay).
 * @see ../🔒️lock/🟦️.ts the lock regeneration that runs the same ingress per workspace */
export async function stageCargoV1(request:StageCargoRequestV1,ports:StageCargoPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
 const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),rule=STAGE_CARGO_PROTOCOL_V1;
 const store=request.store??rule.defaultStore,configuration=request.configuration??rule.defaultConfiguration;
 if(!request.files.length)throw refuseStageRunV1("usage","cargo.arguments");
 if(!(rule.stores as readonly string[]).includes(store))throw refuseStageRunV1("usage","cargo.store",{value:store});
 if(!(rule.configurations as readonly string[]).includes(configuration))throw refuseStageRunV1("usage","cargo.configuration",{value:configuration});
 return withStageOverlayV1(request,ports,async overlay=>{
  const answer=(status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"cargo",stage:request.directory,overlay,status,seconds:Math.round((now()-begin)/100)/10,lines});
  notice(text("progress.cargo",{arguments:request.files.join(" "),store,configuration}));
  try{
   const outcome=await (ports.cargo??stageCargoIngressV1)({overlay,arguments:request.files,store,configuration,environment:stageCargoEnvironmentV1(request),line:notice,...request.signal?{signal:request.signal}:{}});
   return answer(outcome.status===0?"passed":"failed",outcome.output.split("\n").filter(Boolean).slice(-rule.tailLines));
  }catch(error){if(request.signal?.aborted)return answer("cancelled",[]);throw error;}
 });
}
