import {join} from "node:path";
import {agentMeshTextV1,type AgentMeshLanguageV1} from "../🟦️.ts";
import {agentReaderV1,readAgentFileV1,unreadAgentMessagesV1} from "../📬️mailbox/🟦️.ts";

/** 🔔️ The one line a `repo` command adds when its caller has unread agent messages; reads local files only and never fails the command. */
export function agentUnreadNoticeV1(root:string,language:AgentMeshLanguageV1,environment:Readonly<Record<string,string|undefined>>=process.env,nowMs:number=Date.now()):string|undefined{
 try{
  const self=readAgentFileV1<{originId?:string}>(join(root,".cache","f","machine.json"))?.originId;
  if(self===undefined)return undefined;
  const count=unreadAgentMessagesV1(root,self,agentReaderV1(environment),nowMs).length;
  return count===0?undefined:agentMeshTextV1(language,"unread",{count});
 }catch{return undefined;}
}
