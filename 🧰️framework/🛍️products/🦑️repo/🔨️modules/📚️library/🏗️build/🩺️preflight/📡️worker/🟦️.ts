import {isAbsolute} from "node:path";
import {captureOwnedCommandResultV1,finishOwnedCommandChannelInputV1,readOwnedCommandChannelTerminalV1,streamOwnedCommandChannelV1,withOwnedCommandChannelV1,writeOwnedCommandChannelV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import ownedInput from "../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/📥️input/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import type {BuildPreflightFactsV1} from "../🟦️.ts";
import {graphLawOutputObservationsV1,graphLawSegmentsV1,type GraphLawCycleV1,type GraphLawDeclarationV1,type GraphLawEdgeV1,type GraphLawExecutorV1,type GraphLawFindingV1,type GraphLawStepV1,type GraphLawWorldV1} from "../🔁️graph-laws/🟦️.ts";

const port=schema.definitions.NativeWorker.const;
type Messages=readonly Readonly<{en:string;de:string}>[];
type GraphInput=Readonly<{nodes:number;edges:readonly (readonly [number,number])[]}>;
type Cycle=Readonly<{component:readonly number[];edges:readonly number[]}>;
type ObservedPreparation=Readonly<{manifest:string;directory:string;script:string;command:readonly string[];exists:boolean;registered:readonly string[];project?:Readonly<{name:string;root:string;manifest:string;targets:readonly Readonly<{name:string;command:string;outputs:readonly string[]}>[]}>}>;
type PreparationDecision=Readonly<{finding:GraphLawFindingV1}|{step:GraphLawStepV1;declarations:readonly GraphLawDeclarationV1[]}>;
type Publication=Readonly<{id:string;declared:readonly string[];published:readonly string[];declarations:readonly GraphLawDeclarationV1[]}>;
type OutputInput=ReturnType<typeof graphLawOutputObservationsV1>;
type Results={physical:Readonly<{facts:BuildPreflightFactsV1;problems:Messages}>;space:number;requirements:Messages;evaluate:Messages;cycles:readonly Cycle[];preparation:readonly PreparationDecision[];published:readonly GraphLawFindingV1[];outputs:readonly GraphLawFindingV1[]};
type Input<Phase extends keyof Results>=Phase extends "space"|"physical"?string:Phase extends "cycles"?GraphInput:Phase extends "preparation"?readonly ObservedPreparation[]:Phase extends "published"?Publication:Phase extends "outputs"?OutputInput:BuildPreflightFactsV1;

/** 🔖️ Accepts graph decisions only when the selected frontend issued that reader capability. */
export function nativePreflightLawsV1():boolean{
 const executable=process.env[port.lawsEnvironment];
 return executable!==undefined&&isAbsolute(executable)&&executable===process.env.SEMIO_TOOL_REPO;
}

/** 🔗️ Uses only the exact frontend the native launcher bound to this issued operation. */
export function nativePreflightV1(root:string,invocation:ScriptInvocation) {
 const executable=process.env[port.environment];
 if(!executable||!isAbsolute(executable)||executable!==process.env.SEMIO_TOOL_REPO)return undefined;
 return async <Phase extends keyof Results>(phase:Phase,input:Input<Phase>):Promise<Results[Phase]>=>withIssuedResourceControlV1(invocation,`preflight:${phase}`,phase==="outputs"?port.maximumSourceMilliseconds:0,async control=>{
  checkResourceLeaseControl(control);
  await control.publish({resource:`preflight:${phase}`,mode:"shared",elapsedMs:0});
  const outputs=phase==="outputs"?input as OutputInput:undefined;
  const request=Buffer.from(JSON.stringify({version:1,phase,input:outputs?.table??input})+(outputs?"\n":""));
  const maximumBytes=phase==="cycles"||phase==="preparation"||phase==="published"||outputs?port.maximumGraphBytes:port.maximumBytes;
  if(request.byteLength>maximumBytes)throw Error("Bounded preflight request required / Begrenzte Vorprüfungsanfrage erforderlich");
  const maximumFrame=ownedInput.definitions.Policy.const.maximumBinaryBytes,frames:{version:1;base64:string}[]=[];
  for(let begin=0;begin<request.length;begin+=maximumFrame)frames.push({version:1,base64:request.subarray(begin,begin+maximumFrame).toString("base64")});
  const options={control,env:{},output:{maximumBytes,maximumLines:port.maximumLines}};
  const result=outputs?await (async()=>{
   let stdout="",stderr="",bytes=0;
   const sink=(append:(text:string)=>void)=>({write(text:string,complete:(error?:Error|null)=>void){
    bytes+=Buffer.byteLength(text);
    if(bytes>maximumBytes){complete(Error("Bounded preflight reply required / Begrenzte Vorprüfungsantwort erforderlich"));return;}
    append(text);complete();
   }});
   const {capture}=await withOwnedCommandChannelV1(executable,[port.argument,port.sourceArgument],root,options,async channel=>{
    await streamOwnedCommandChannelV1(channel,{streamInput:true,stdout:sink(text=>{stdout+=text;}),stderr:sink(text=>{stderr+=text;})});
    for(const frame of frames)await writeOwnedCommandChannelV1(channel,frame);
    const buffer=Buffer.allocUnsafe(port.maximumSourcePathBytes*4);
    let used=0,total=0;
    const flush=async()=>{
     if(used===0)return;
     await writeOwnedCommandChannelV1(channel,{version:1,base64:buffer.subarray(0,used).toString("base64")});
     used=0;
    };
    for(const path of outputs.sources){
     checkResourceLeaseControl(control);
     const length=Buffer.byteLength(path)+1;
     total+=length;
     if(length>port.maximumSourcePathBytes||total>port.maximumSourceBytes||path.includes("\0"))throw Error("Bounded preflight source paths required / Begrenzte Vorprüfungsquellpfade erforderlich");
     if(used+length>buffer.length)await flush();
     used+=buffer.write(path,used,length-1,"utf8");
     buffer[used++]=0;
    }
    await flush();
    await finishOwnedCommandChannelInputV1(channel);
    await readOwnedCommandChannelTerminalV1(channel);
   });
   return {...capture,stdout,stderr};
  })():await captureOwnedCommandResultV1(executable,[port.argument],root,{...options,input:frames});
  checkResourceLeaseControl(control);
  if(result.status!==0||result.signal!==null||result.stderr!==""){
   const language=process.env.SEMIO_LANGUAGE,summary=language==="en"||language==="de"?texts.observation[language]:texts.observation.en+" / "+texts.observation.de;
   throw Error([summary,result.stderr.trim()].filter(Boolean).join("\n"));
  }
  const answer=JSON.parse(result.stdout);
  if(validateJsonSchemaSubset(schema.definitions.NativeReply,answer,schema).length||answer.phase!==phase)throw Error("Invalid preflight observation / Ungültige Vorprüfungsbeobachtung");
  return answer.result;
 });
}

/** 🪜️ Sends physical preparation facts to the native evaluator and runs only eligible issued steps. */
export async function nativeGraphPreparationV1(reader:NonNullable<ReturnType<typeof nativePreflightV1>>,world:GraphLawWorldV1,executor:GraphLawExecutorV1|undefined,signal:AbortSignal):Promise<GraphLawFindingV1[]>{
 if(!world.recipes.length)return [];
 const files=new Set(world.files),projects=new Map(world.projects.map(project=>[project.root,project]));
 const observations=world.recipes.map(recipe=>{
  signal.throwIfAborted();
  const script=graphLawSegmentsV1(`${recipe.directory}/${recipe.script}`,"").join("/"),project=projects.get(script.split("/").slice(0,-1).join("/"));
  return {...recipe,script,exists:files.has(script),registered:world.scripts[script]??[],...project?{project:{name:project.name,root:project.root,manifest:project.manifest,targets:Object.entries(project.targets).flatMap(([name,target])=>target.command===undefined?[]:[{name,command:target.command,outputs:target.outputs??[]}])}}:{}};
 });
 const findings:GraphLawFindingV1[]=[];
 for(const decision of await reader("preparation",observations)){
  signal.throwIfAborted();
  if("finding" in decision){findings.push(decision.finding);continue;}
  if(executor){
   const {step,declarations}=decision,published=await executor(step,signal);
   signal.throwIfAborted();
   findings.push(...await reader("published",{id:step.id,declared:step.declared,published,declarations}));
  }
 }
 return findings;
}

/** 🔂️ Resolves native cycle edge positions back to their original declarations. */
export async function nativeGraphCyclesV1(reader:NonNullable<ReturnType<typeof nativePreflightV1>>,edges:readonly GraphLawEdgeV1[]):Promise<GraphLawCycleV1[]>{
 const nodes=[...new Set(edges.flatMap(edge=>[edge.from,edge.to]))].sort(),index=new Map(nodes.map((name,at)=>[name,at]));
 const reported=await reader("cycles",{nodes:nodes.length,edges:edges.map(edge=>[index.get(edge.from)!,index.get(edge.to)!])});
 return reported.map(cycle=>{
  const component=cycle.component.map((at):string|undefined=>nodes[at]),chain=cycle.edges.map(at=>edges[at]);
  const members=new Set(component);
  if(component.includes(undefined)||members.size!==component.length||chain.some((edge,at)=>!edge||!members.has(edge.from)||edge.to!==chain[(at+1)%chain.length]?.from))throw Error("Invalid graph cycle observation / Ungültige Graphzyklusbeobachtung");
  return {component:component as string[],edges:chain as GraphLawEdgeV1[]};
 });
}
