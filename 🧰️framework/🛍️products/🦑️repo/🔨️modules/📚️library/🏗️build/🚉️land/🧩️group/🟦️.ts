/** 🧩️ Every landing is one change group: its files are held while they are written and leave this machine as one set.
 * @see ../../../../🤝️shared-worktree/🧩️change-group/🟦️.ts */
import {landApplyV1,type LandApplyPortsV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {groupedApplyV1} from "../../../../🤝️shared-worktree/🧩️change-group/🟦️.ts";
import type {LandLanguageV1} from "../📖️texts/🟦️.ts";

export function landGroupedApplyV1(root:string,changeset:LandChangesetV1,ports:LandApplyPortsV1,author:string,language:LandLanguageV1,say:(line:string)=>void,limits?:LandPolicyV1):void{
 const members=changeset.entries.map(entry=>({path:entry.path,after:entry.op==="write"?changeset.bytes.get(entry.path)!:null}));
 const result=groupedApplyV1(root,members,{author},release=>landApplyV1(root,changeset,{...ports,before:step=>{if(step.phase==="delete")release();ports.before?.(step);}},limits));
 if(!result.grouped)say(result.refusal![language]);
}
