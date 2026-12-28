/** 🕸️ One round of a landing: the manifest lists of the live tree and the overlay, one crate graph per tree, and a line for every step that takes long.
 * @see ../🧭️flow/🟦️.ts @see ../../🦀️rust-change/🗂️manifests/🟦️.ts */
import {resolve} from "node:path";
import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {rustGraphRoundV1} from "../../🦀️rust-change/🟦️.ts";
import {rustManifestIndexV1,rustOverlayManifestsV1,rustSlowStepV1} from "../../🦀️rust-change/🗂️manifests/🟦️.ts";
import {rustTextV1} from "../../🦀️rust-change/📖️texts/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../🔬️test-file/🟦️.ts";
import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import type {LandChangesetV1,LandPolicyV1} from "../🟦️.ts";
import type {LandLanguageV1} from "../📖️texts/🟦️.ts";

type SayV1=Readonly<{language:LandLanguageV1;notice:(line:string)=>void}>;

/** 🔂️ Runs one round of a landing under one graph per tree; a changeset without Rust prepares nothing. */
export async function landGraphRoundV1<Value>(input:SayV1&Readonly<{root:string;overlay:string;changeset:LandChangesetV1;limits:LandPolicyV1;environment:NodeJS.ProcessEnv;signal?:AbortSignal}>,work:()=>Promise<Value>):Promise<Value>{
 const {root,overlay,changeset,language,notice}=input;
 if(!changeset.entries.some(entry=>input.limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension))))return work();
 const {RESIDENT_EXCLUDES_V1}=await import("../../🏡️resident/⌨️command/🟨️.mjs");
 const {manifests}=await rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),journal:connectChangeJournalV1(root,input.environment),coverage:RESIDENT_EXCLUDES_V1,...input.signal?{signal:input.signal}:{},tick:rustSlowStepV1((seconds,folders:number)=>notice(rustTextV1(language,"progress.manifests",{folders,seconds})))});
 return rustGraphRoundV1({manifests:new Map([[resolve(root),manifests],[resolve(overlay),rustOverlayManifestsV1(manifests,overlay,changeset.entries)]]),tick:rustSlowStepV1((seconds,done:number,total:number)=>notice(rustTextV1(language,"progress.crates",{done,total,seconds})))},work);
}

/** 🦀️ The progress of the source reads of one recheck. */
export const landSourceProgressV1=({language,notice}:SayV1):((count:number)=>void)=>rustSlowStepV1((seconds,count:number)=>notice(rustTextV1(language,"progress.sources",{count,seconds})));

/** 🎯️ The affected tests of a changeset in its overlay, saying how far the selection is when it takes long. */
export const landSelectAffectedV1=(request:Readonly<{overlay:string;paths:readonly string[]}>,{language,notice}:SayV1):Promise<readonly string[]>=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1(),{progress:rustSlowStepV1((seconds,done:number,total:number,tests:number)=>notice(rustTextV1(language,"progress.affected",{done,total,tests,seconds})))}).then(selection=>selection.tests);
