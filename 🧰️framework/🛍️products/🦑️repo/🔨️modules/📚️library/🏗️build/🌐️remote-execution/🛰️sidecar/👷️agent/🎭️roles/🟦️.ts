import {mkdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {storeGateV1,type StoreGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {readySilenceStatusFileV1} from "../../🚦️ready/💔️silence/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📐️ The declared role-state policy (`Policy` of `./🧬️schema/🔣️.json`). */
export const AGENT_ROLES_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type AgentRoleV1=keyof typeof schema.definitions.Policy.const.switches;
export type AgentRoleSwitchV1=(typeof schema.definitions.Policy.const.switches)[AgentRoleV1];
export type AgentRoleDecisionV1=Readonly<{state:"started";atMs:number}>|Readonly<{state:"off";switch:AgentRoleSwitchV1;atMs:number}>|Readonly<{state:"failed";exit:number|null;reason:string;atMs:number}>;
/** 🧾️ The record of the role decisions of one agent (`RoleState` of the schema). */
export type AgentRoleStateV1=Readonly<{version:1;pid:number;agentVersion:string;wallMs:number;roles:Readonly<Partial<Record<AgentRoleV1,AgentRoleDecisionV1>>>}>;
/** ✍️ What the agent hands its role supervisors: `decide` records one decision (never throws), `current` the record as written, `published` resolves once the store holds the newest record or gave up on it. */
export type AgentRoleRecorderV1=Readonly<{decide(role:AgentRoleV1,decision:AgentRoleDecisionV1):void;current():AgentRoleStateV1|undefined;published():Promise<void>}>;

const validator=compileJsonSchemaSubset({$ref:"#/definitions/RoleState"},schema);

/** ✅️ The schema errors of a role-state record (empty when it is one). */
export const agentRoleStateErrorsV1=(value:unknown):readonly string[]=>validator.validate(value);

/** 🔌️ The switch that keeps `role` from starting: its switch when the service environment sets it to exactly `off`, else `null`. A pure function.
 * @see ./🧪️tests/🧫️cases.json `switches` */
export function agentRoleSwitchedOffV1(role:AgentRoleV1,environment:Readonly<Record<string,string|undefined>>):AgentRoleSwitchV1|null{
 const name=AGENT_ROLES_POLICY_V1.switches[role];
 return environment[name]==="off"?name:null;
}

/** ✂️ The reason of a failed role as the record keeps it: white space folded, trimmed, cut to `reasonCharacters` code points. */
export const agentRoleReasonV1=(text:string):string=>Array.from(text.replace(/\s+/gu," ").trim()).slice(0,AGENT_ROLES_POLICY_V1.reasonCharacters).join("");

/** 🔁️ The record after one decision of the agent `pid`: a record of another agent is replaced by a fresh one, a decision that repeats the recorded one (the same state, the same switch, exit and reason) answers `previous` itself, so a role that is started again for new code writes nothing. A pure function.
 * @see ./🧪️tests/🧫️cases.json `next` @see ./🧪️tests/🐍️.py */
export function agentRoleStateNextV1(previous:AgentRoleStateV1|undefined,input:Readonly<{pid:number;agentVersion:string;role:AgentRoleV1;decision:AgentRoleDecisionV1}>):AgentRoleStateV1{
 const decision:AgentRoleDecisionV1=input.decision.state==="failed"?{...input.decision,reason:agentRoleReasonV1(input.decision.reason)}:input.decision,own=previous!==undefined&&previous.pid===input.pid?previous:undefined,before=own?.roles[input.role];
 if(before!==undefined&&before.state===decision.state&&(before.state!=="off"||decision.state!=="off"||before.switch===decision.switch)&&(before.state!=="failed"||decision.state!=="failed"||before.exit===decision.exit&&before.reason===decision.reason))return own!;
 return {version:1,pid:input.pid,agentVersion:input.agentVersion,wallMs:decision.atMs,roles:{...own?.roles,[input.role]:decision}};
}

/** 🗺️ Where the agent of `environment` publishes its record: beside `ready.json` in its origin folder of the fleet store (`SEMIO_FLEET_STORE_ROOT`, `SEMIO_FLEET_ORIGIN`); `undefined` without a store or a valid origin. */
export function agentRolesStoreV1(environment:Readonly<Record<string,string|undefined>>):Readonly<{root:string;file:string}>|undefined{
 const ready=readySilenceStatusFileV1(environment);
 return ready===undefined?undefined:{root:environment.SEMIO_FLEET_STORE_ROOT!,file:join(dirname(ready),AGENT_ROLES_POLICY_V1.storeName)};
}

/** 📍️ The local record of the agent of the worktree `root`: `.cache/f/sidecars/<file>`, beside the record the sidecar supervisor keeps of the agent.
 * @see ../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts `sidecarFilesV1` */
export const agentRolesFileV1=(root:string):string=>join(root,".cache","f","sidecars",AGENT_ROLES_POLICY_V1.file);

async function publishAtomicV1(file:string,text:string):Promise<void>{
 const stage=`${file}.${process.pid}.${Date.now()}.roles.tmp`;
 try{await mkdir(dirname(file),{recursive:true});await writeFile(stage,text,{flag:"wx"});await rename(stage,file);}catch(error){await rm(stage,{force:true}).catch(()=>undefined);throw error;}
}

/** 🎭️ The recorder of the role decisions of one agent: every decision that changes the record is validated, written atomically to the local `file` at once (temporary file and rename) and published to `store` in the background, only through the awaited question of the store gate and with asynchronous writes, so a store that does not answer never blocks a role; decisions that arrive while a publication runs are folded into one more write of the newest record. A failed write is said through `report` in both languages.
 * @see ./🧬️schema/🔣️.json */
export function createAgentRoleStateV1(input:Readonly<{file:string;store?:Readonly<{root:string;file:string}>;pid:number;agentVersion:string;gate?:StoreGateV1;report?:(line:string)=>void}>):AgentRoleRecorderV1{
 const gate=input.gate??storeGateV1,store=input.store;
 let state:AgentRoleStateV1|undefined,dirty=false,running=false,publishing:Promise<void>=Promise.resolve();
 const say=(where:string,error:unknown):void=>{const text=error instanceof Error?error.message:String(error);input.report?.(`role state: the ${where} record could not be written (${text}) / Rollenzustand: der ${where==="local"?"lokale":"veröffentlichte"} Satz konnte nicht geschrieben werden (${text})`);};
 const publish=async():Promise<void>=>{
  try{while(dirty&&store!==undefined){dirty=false;const text=JSON.stringify(state);try{if(await gate.settle(store.root)==="ok")await publishAtomicV1(store.file,text);}catch(error){say("published",error);}}}
  finally{running=false;}
 };
 return Object.freeze({
  decide(role:AgentRoleV1,decision:AgentRoleDecisionV1):void{
   const next=agentRoleStateNextV1(state,{pid:input.pid,agentVersion:input.agentVersion,role,decision});
   if(next===state)return;
   const errors=agentRoleStateErrorsV1(next);
   if(errors.length>0){say("local",errors[0]);return;}
   state=next;
   const stage=`${input.file}.${process.pid}.roles.tmp`;
   try{mkdirSync(dirname(input.file),{recursive:true});writeFileSync(stage,JSON.stringify(next));renameSync(stage,input.file);}catch(error){rmSync(stage,{force:true});say("local",error);}
   if(store===undefined)return;
   dirty=true;
   if(!running){running=true;publishing=publish();}
  },
  current:()=>state,
  published:()=>publishing,
 });
}
