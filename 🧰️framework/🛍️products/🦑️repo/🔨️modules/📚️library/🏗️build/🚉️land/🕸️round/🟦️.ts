/** 🕸️ One round of a landing: the manifest lists of the live tree and the overlay, one crate graph per tree, and a line for every step that takes long.
 * @see ../🧭️flow/🟦️.ts @see ../../🦀️rust-change/🗂️manifests/🟦️.ts */
import {resolve} from "node:path";
import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {rustGraphRoundV1,rustGraphYieldingV1} from "../../🦀️rust-change/🟦️.ts";
import {rustManifestIndexV1,rustOverlayManifestsV1,rustSlowStepV1} from "../../🦀️rust-change/🗂️manifests/🟦️.ts";
import {rustTextV1} from "../../🦀️rust-change/📖️texts/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../🔬️test-file/🟦️.ts";
import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import type {LandChangesetV1,LandPolicyV1} from "../🟦️.ts";
import {landTextV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";

type SayV1=Readonly<{language:LandLanguageV1;notice:(line:string)=>void}>;

/** 👣️ One named step before the gates: a line when it starts, one at least every `every` milliseconds while it runs (from its own `tick`, and from a timer while it yields), and one with its count and seconds when it ends. */
export async function landStepV1<Value>({language,notice}:SayV1,step:LandTextKeyV1,work:(tick:(count:number)=>void)=>Promise<Value>,count:(value:Value)=>number,now:()=>number=Date.now,every:number=10000):Promise<Value>{
 const begin=now(),name=landTextV1(language,step);
 let last=begin,seen=0;
 const say=():void=>{last=now();notice(landTextV1(language,"step.running",{step:name,count:seen,seconds:Math.round((last-begin)/1000)}));};
 notice(landTextV1(language,"step.start",{step:name}));
 const timer=setInterval(say,every);
 try{
  const value=await work(done=>{seen=done;if(now()-last>=every)say();});
  notice(landTextV1(language,"step.done",{step:name,count:count(value),seconds:Math.round((now()-begin)/100)/10}));
  return value;
 }finally{clearInterval(timer);}
}

/** 🔂️ Runs one round of a landing under one graph per tree; a changeset without Rust prepares nothing. */
export async function landGraphRoundV1<Value>(input:SayV1&Readonly<{root:string;overlay:string;changeset:LandChangesetV1;limits:LandPolicyV1;environment:NodeJS.ProcessEnv;signal?:AbortSignal}>,work:()=>Promise<Value>):Promise<Value>{
 const {root,overlay,changeset,language,notice}=input;
 if(!changeset.entries.some(entry=>input.limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension))))return work();
 const {RESIDENT_EXCLUDES_V1}=await import("../../🏡️resident/⌨️command/🟨️.mjs");
 const {manifests}=await landStepV1(input,"step.manifests",tick=>rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),journal:connectChangeJournalV1(root,input.environment),coverage:RESIDENT_EXCLUDES_V1,...input.signal?{signal:input.signal}:{},tick}),index=>index.manifests.length);
 const lists=new Map([[resolve(root),manifests],[resolve(overlay),rustOverlayManifestsV1(manifests,overlay,changeset.entries)]]);
 const graphs=await landStepV1(input,"step.graph",async tick=>{
  const found=new Map<string,Awaited<ReturnType<typeof rustGraphYieldingV1>>>();
  for(const [tree,list] of lists)found.set(tree,await rustGraphYieldingV1(tree,{manifests:list,tick:done=>tick(done),...input.signal?{signal:input.signal}:{}}));
  return found;
 },found=>[...found.values()].reduce((sum,graph)=>sum+graph.directories.size,0));
 return rustGraphRoundV1({manifests:lists,graphs},work);
}

/** 🦀️ The progress of the source reads of one recheck. */
export const landSourceProgressV1=({language,notice}:SayV1):((count:number)=>void)=>rustSlowStepV1((seconds,count:number)=>notice(rustTextV1(language,"progress.sources",{count,seconds})));

/** 🎯️ The affected tests of a changeset in its overlay, saying how far the selection is when it takes long. */
export const landSelectAffectedV1=(request:Readonly<{overlay:string;paths:readonly string[];signal?:AbortSignal}>,{language,notice}:SayV1):Promise<readonly string[]>=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1(),{ranked:true,...request.signal?{signal:request.signal}:{},progress:rustSlowStepV1((seconds,done:number,total:number,tests:number)=>notice(rustTextV1(language,"progress.affected",{done,total,tests,seconds})))}).then(selection=>selection.tests);
