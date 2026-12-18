import {readdirSync,rmSync,statSync} from "node:fs";
import {readdir} from "node:fs/promises";
import {homedir} from "node:os";
import {join} from "node:path";
import {agentSessionRegistryRootV1,agentSessionStoreV1,listAgentSessionsV1,type AgentSessionV1} from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {stageOverlayNameV1} from "../../🚉️land/🎭️stage-run/🟦️.ts";
import stageSchema from "../../🚉️land/🎭️stage-run/🧬️schema/🔣️.json" with {type:"json"};
import syncSchema from "../../🚉️land/🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json" with {type:"json"};

const protocol=stageSchema.definitions.Protocol.const;

/** 🪣️ What names a stage overlay and the files that belong to it: the folder `st-<lane>-<6 hex>` and, beside it, its writer lock, its sync manifest and the `.real` folder set aside during a run.
 * @see ../../🚉️land/🎭️stage-run/🧬️schema/🔣️.json
 * @see ../../🚉️land/🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json */
export const STAGE_SWEEP_V1=Object.freeze({
 prefix:protocol.prefix,
 folder:new RegExp("^"+protocol.prefix.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")+"[A-Za-z0-9._-]+-[0-9a-f]{"+protocol.hashCharacters+"}$","u"),
 sidecars:Object.freeze([protocol.writerLockSuffix,syncSchema.definitions.Policy.const.manifestSuffix,protocol.realSuffix]),
 hashCharacters:protocol.hashCharacters,
});

/** 🔎️ Whether a directory entry is the folder of a stage overlay (its lock, manifest and `.real` files are not). */
export const stageFolderV1=(name:string):boolean=>STAGE_SWEEP_V1.folder.test(name)&&!STAGE_SWEEP_V1.sidecars.some(suffix=>name.endsWith(suffix));

/** 🏷️ The lane label inside a stage folder name: `st-agent-1-ab12cd` is `agent-1`. */
export const stageLabelV1=(name:string):string=>name.slice(STAGE_SWEEP_V1.prefix.length,-(STAGE_SWEEP_V1.hashCharacters+1));

/** 🏷️ The labels a session owns: the lane of a stage is cut to the same letters, digits and `._-` and the same length as the label of its folder, so a session owns the stages whose lane starts with its id, its agent or its cargo lane. */
export const stageLabelsOfSessionV1=(session:Pick<AgentSessionV1,"id"|"agent"|"resources">):ReadonlySet<string>=>new Set([session.id,session.agent.id,session.resources.cargo.lane].map(lane=>stageLabelV1(stageOverlayNameV1("",lane))));

/** 🔐️ Whether the writer lock of a stage is held by a live process: the lock file is taken without waiting and given back at once; a file that cannot be opened counts as held, and a stage without a lock file is free.
 * @see ../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts */
export function cacheStageLockHeldV1(lock:string):boolean{
 try{statSync(lock);}catch(error){return (error as NodeJS.ErrnoException).code!=="ENOENT";}
 let writer;try{writer=preparePersistentPhysicalLockV1(lock);}catch{return true;}
 try{return !writer.tryLock("exclusive");}catch{return true;}finally{writer.close();}
}

/** 👥️ The labels of the stages whose agent session is not gone, over every checkout of the registry. A registry that cannot be read names nobody, so the lock and the quiet time alone protect a stage. */
export function cacheLiveStageOwnersV1(registry:string=agentSessionRegistryRootV1(),alive?:(pid:number)=>boolean,now?:number):ReadonlySet<string>{
 const owners=new Set<string>();
 let worktrees:string[];try{worktrees=readdirSync(registry,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&/^[0-9a-f]{12}$/u.test(entry.name)).map(entry=>entry.name);}catch{return owners;}
 for(const worktree of worktrees)for(const row of listAgentSessionsV1(agentSessionStoreV1(registry,worktree),{...alive===undefined?{}:{alive},...now===undefined?{}:{now}}))if(row.state!=="gone")for(const label of stageLabelsOfSessionV1(row.session))owners.add(label);
 return owners;
}

/** 🛡️ Names what holds one stage, `undefined` when nothing does: its writer lock is held by a live process, or its agent session is not gone.
 * @see ./🧪️tests/🟦️.ts */
export async function cacheStageHolderV1(stage:string,ports:Readonly<{stageLockHeld?:(lock:string)=>boolean;stageOwners?:()=>ReadonlySet<string>}>={}):Promise<string|undefined>{
 const name=stage.split(/[\\/]/u).at(-1)!;
 if((ports.stageLockHeld??cacheStageLockHeldV1)(stage+STAGE_SWEEP_V1.sidecars[0]))return "stage-lock:"+name;
 const label=stageLabelV1(name);
 return (ports.stageOwners??(()=>cacheLiveStageOwnersV1()))().has(label)?"session:"+label:undefined;
}

/** 📋️ The stage folders directly below one overlay base. */
export async function cacheStageFoldersV1(base:string):Promise<string[]>{
 try{return (await readdir(base,{withFileTypes:true})).filter(entry=>entry.isDirectory()&&stageFolderV1(entry.name)).map(entry=>entry.name).sort();}catch{return [];}
}

/** 🧮️ The budget of the stages of one checkout: what the area may use less what everything else of the area uses. Pure and language-agnostic.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export const stageBudgetBytesV1=(areaBudgetBytes:number,otherBytes:number):number=>Math.max(0,areaBudgetBytes-otherBytes);

/** 🧹️ Deletes the files that belong to a removed stage folder (writer lock, sync manifest, set-aside folder). */
export function removeStageSidecarsV1(stage:string):number{
 let removed=0;
 for(const suffix of STAGE_SWEEP_V1.sidecars)try{rmSync(stage+suffix,{recursive:true,force:true});removed++;}catch{}
 return removed;
}

/** 🤖️ Releases the stages of one agent session that no process holds, with their lock, manifest and `.real` files; a stage under a held lock stays. The bases are the folders under `~/.l`, one per checkout.
 * @see ../../🪪️agent-sessions/🟦️.ts */
export function releaseSessionStagesV1(session:Pick<AgentSessionV1,"id"|"agent"|"resources">,options:Readonly<{root?:string;lockHeld?:(lock:string)=>boolean}>={}):Readonly<{released:number;kept:number}>{
 const root=options.root??join(homedir(),".l"),labels=stageLabelsOfSessionV1(session),held=options.lockHeld??cacheStageLockHeldV1;
 let released=0,kept=0,bases:string[];try{bases=readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&/^[0-9a-f]{4}$/u.test(entry.name)).map(entry=>join(root,entry.name));}catch{return {released,kept};}
 for(const base of bases){
  let names:string[];try{names=readdirSync(base,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&stageFolderV1(entry.name)).map(entry=>entry.name);}catch{continue;}
  for(const name of names.filter(row=>labels.has(stageLabelV1(row)))){
   const stage=join(base,name);
   if(held(stage+STAGE_SWEEP_V1.sidecars[0])){kept++;continue;}
   try{rmSync(stage,{recursive:true,force:true});removeStageSidecarsV1(stage);released++;}catch{kept++;}
  }
 }
 return {released,kept};
}
