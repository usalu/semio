import {realpathSync} from "node:fs";
import {basename,join} from "node:path";
import {agentSessionRegistryRootV1,agentSessionStoreV1,agentSessionWorktreeKeyV1,listAgentSessionsV1} from "../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🗄️store/🟦️.ts";
import {AGENT_MESH_V1,type AgentSessionEntryV1} from "../🟦️.ts";
import {agentNamesV1,readAgentFileV1} from "../📬️mailbox/🟦️.ts";

/** 📝️ The latest claim note of every agent of this machine: the only title published, because agents write it for others to see. */
export function agentClaimTitlesV1(store:string,self:string):ReadonlyMap<string,string>{
 const folder=join(store,"v1","origins",self,"claims"),titles=new Map<string,string>();
 for(const name of agentNamesV1(folder)){
  const claim=readAgentFileV1<{agent?:unknown;note?:unknown}>(join(folder,name));
  if(typeof claim?.agent==="string"&&typeof claim.note==="string")titles.set(claim.agent,claim.note.replace(/\s+/gu," ").slice(0,120));
 }
 return titles;
}

/** 🧭️ The agent sessions of this checkout that the session registry saw lately; no file of any client is opened. */
export function localAgentSessionsV1(input:Readonly<{root:string;store:string;self:string;environment:Readonly<Record<string,string|undefined>>;now?:number}>):AgentSessionEntryV1[]{
 const now=input.now??Date.now(),titles=agentClaimTitlesV1(input.store,input.self),found=new Map<string,AgentSessionEntryV1>();
 const registry=agentSessionStoreV1(agentSessionRegistryRootV1(input.environment),agentSessionWorktreeKeyV1(realpathSync(input.root)));
 for(const {session,lastSeenMs} of listAgentSessionsV1(registry,{now})){
  const agent=session.agent as Readonly<{id?:string;client?:string}>,id=agent.id??session.id;
  if(!/^[A-Za-z0-9._-]{1,64}$/u.test(id)||now-lastSeenMs>AGENT_MESH_V1.sessionGoneMs||lastSeenMs<=(found.get(id)?.lastActivityMs??0))continue;
  const client=agent.client==="claude"||agent.client==="codex"||agent.client==="cursor"||agent.client==="agy"?agent.client:"other";
  found.set(id,{id,client,title:titles.get(id)??null,state:now-lastSeenMs>AGENT_MESH_V1.sessionIdleMs?"idle":"working",folder:basename(input.root),lastActivityMs:Math.round(lastSeenMs)});
 }
 return [...found.values()].sort((left,right)=>right.lastActivityMs-left.lastActivityMs);
}
