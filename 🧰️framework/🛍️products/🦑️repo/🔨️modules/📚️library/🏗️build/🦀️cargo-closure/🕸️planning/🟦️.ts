import {Transform,type Readable} from "node:stream";
import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {StringDecoder} from "node:string_decoder";
import {registerCargoClosePlannerV1} from "../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {CLOSED_WORKSPACE_POLICY_V1} from "../🟦️.ts";
import {closeCargoInvocationV1,rebaserV1,selectionOfV1,type CloseInputV1,type ClosedInvocationV1,type FullInvocationV1,type RebaserV1} from "../🔌️invocation/🟦️.ts";

const policy=schema.definitions.Policy.const;
/** 🕸️ One planning or compile invocation closed to the crates its selection reaches: `arguments` turns any later argument vector of the same selection (the `metadata` of the plan, the unit graph, the compile) into the one that names the generated manifest, `text`, `value` and `stream` bring everything Cargo prints back to checkout paths. */
export type ClosedPlanningV1=Readonly<{kind:"closed";notice:string;generated:string;manifest:string;crates:number;members:number;source(path:string):string|undefined;arguments(args:readonly string[]):string[]|undefined;text(text:string):string;value<T>(value:T):T;rebaser():RebaserV1;stream(source:NodeJS.ReadableStream):Readable;invocation:ClosedInvocationV1}>;

/** 🔀️ Replaces the manifest argument of a vector by `target` in either spelling, or adds it after the subcommand; `undefined` for a vector that must stay on the whole workspace (a subcommand that is neither planned nor `metadata`, or a `metadata` that wants the member list).
 * @see ../🧬️schema/🔣️.json */
export function swapManifestArgumentV1(args:readonly string[],target:string):string[]|undefined{
 const command=args[0]??"";
 if(!(policy.planningCommands as readonly string[]).includes(command)&&command!==policy.metadataCommand)return undefined;
 const boundary=args.indexOf("--"),head=boundary<0?args.length:boundary;
 if(command===policy.metadataCommand&&args.slice(0,head).some(word=>(policy.memberListFlags as readonly string[]).includes(word)))return undefined;
 const result=[...args];
 for(let index=1;index<head;index++){
  if(result[index]===policy.manifestFlag){if(index+1>=head)return undefined;result[index+1]=target;return result;}
  if(result[index]!.startsWith(policy.manifestFlag+"=")){result[index]=policy.manifestFlag+"="+target;return result;}
 }
 result.splice(1,0,policy.manifestFlag,target);
 return result;
}

/** 🧵️ A readable that gives `source` with every generated path turned back into its checkout path, chunk boundaries of multi-byte text and of the path itself included. */
export function rebaseStreamV1(source:NodeJS.ReadableStream,rebaser:RebaserV1):Readable{
 const decoder=new StringDecoder("utf8");
 return source.pipe(new Transform({decodeStrings:false,transform(chunk:Buffer|string,_encoding,done){done(null,rebaser.push(typeof chunk==="string"?chunk:decoder.write(chunk)));},flush(done){done(null,rebaser.flush()+decoder.end());}}).setEncoding("utf8"));
}

/** 🪞️ Maps only entries materialized by this closed invocation, rejecting its generated files. */
export function closedWorkspaceSourceV1(answer:ClosedInvocationV1,path:string):string|undefined{
  const local=relative(answer.generated,resolve(path));
  if(!local||isAbsolute(local)||local===".."||local.startsWith(".."+sep))return undefined;
  const workspace=answer.workspace.workspace==="."?"":answer.workspace.workspace;
  if(local===CLOSED_WORKSPACE_POLICY_V1.mirror.file||local===join(workspace,CLOSED_WORKSPACE_POLICY_V1.manifest)||local===join(workspace,CLOSED_WORKSPACE_POLICY_V1.lock))throw Error("Generated Cargo workspace input cannot stand for an authored source");
  const parts=local.split(sep), chain=workspace?workspace.split("/"):[];
  for(let level=0;level<=chain.length;level++){
   if(!answer.workspace.chain[level]?.includes(parts[level]!))throw Error("Compiler source is not an issued workspace mirror entry");
   if(level===chain.length||parts[level]!==chain[level])break;
  }
  return resolve(answer.workspace.root,local);
}

/** 🔭️ Closes the invocation `input.args` selects (`-p` names or the package of the manifest) for the planning that follows it: `undefined` fields never occur, the answer is either the whole workspace with its reason or a {@link ClosedPlanningV1}. */
export function closePlanningV1(input:CloseInputV1):FullInvocationV1|ClosedPlanningV1{
 const answer=closeCargoInvocationV1(input);
 if(answer.kind==="full")return answer;
 const target=selectionOfV1(answer.args)!.manifest!;
 const text=(value:string):string=>{const rebaser=answer.rebaser();return rebaser.push(value)+rebaser.flush();};
 const source=(path:string)=>closedWorkspaceSourceV1(answer,path);
 return Object.freeze({kind:"closed",notice:answer.notice,generated:answer.generated,manifest:target,crates:answer.workspace.crates.length,members:answer.workspace.members.length,source,invocation:answer,rebaser:answer.rebaser,text,arguments:(args:readonly string[])=>swapManifestArgumentV1(args,target),value:<T>(value:T):T=>JSON.parse(text(JSON.stringify(value))) as T,stream:(source:NodeJS.ReadableStream)=>rebaseStreamV1(source,answer.rebaser())});
}

/** 🧿️ The planner the repository layer registers: the closed planning of a request, or `undefined` with the reason on stderr when the whole workspace must run. */
export function planCargoClosureV1(request:Parameters<Parameters<typeof registerCargoClosePlannerV1>[0]>[0]):ClosedPlanningV1|undefined{
 const answer=closePlanningV1(request);
 if(answer.kind==="full"){if(!answer.silent)process.stderr.write("[cargo] "+answer.notice+"\n");return undefined;}
 return answer;
}

registerCargoClosePlannerV1(planCargoClosureV1);
