import {mkdirSync,readdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {agentMessageForV1,type AgentMessageV1} from "../🟦️.ts";

/** 📂️ Where a checkout keeps the local state of the mesh: never replicated. */
export const agentMailboxRootV1=(root:string):string=>join(root,".cache","f","agents");
/** 🙋️ Who is reading on this machine: the agent session of the calling client, else the person. */
export const agentReaderV1=(environment:Readonly<Record<string,string|undefined>>=process.env):string=>[environment.SEMIO_AGENT_ID,environment.CLAUDE_CODE_SESSION_ID,environment.CODEX_THREAD_ID].find(value=>value!==undefined&&/^[A-Za-z0-9._-]{1,64}$/u.test(value))??"person";
/** 💾️ Writes one local file atomically. */
export function writeAgentFileV1(path:string,text:string):void{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text,{mode:0o600});renameSync(temporary,path);}
/** 📃️ The names in a folder, none when it is missing. */
export const agentNamesV1=(folder:string):string[]=>{try{return readdirSync(folder).filter(name=>!name.endsWith(".tmp")).sort();}catch{return[];}};
/** 📖️ A JSON file, nothing when missing or broken. */
export const readAgentFileV1=<T>(path:string):T|undefined=>{try{return JSON.parse(readFileSync(path,"utf8")) as T;}catch{return undefined;}};

/** 📬️ The messages already verified and delivered to this machine that a reader has not read, oldest first. */
export function unreadAgentMessagesV1(root:string,self:string,reader:string,nowMs:number,all=false):AgentMessageV1[]{
 const mailbox=agentMailboxRootV1(root),seen=new Set(agentNamesV1(join(mailbox,"read",reader)));
 return agentNamesV1(join(mailbox,"inbox")).map(name=>readAgentFileV1<AgentMessageV1>(join(mailbox,"inbox",name))).filter((message):message is AgentMessageV1=>message!==undefined&&agentMessageForV1(message,self,reader,nowMs)&&(all||!seen.has(message.id))).sort((left,right)=>left.issuedAtMs-right.issuedAtMs);
}
/** 👁️ Remembers that a reader has seen a message. */
export const markAgentMessageReadV1=(root:string,reader:string,id:string):void=>writeAgentFileV1(join(agentMailboxRootV1(root),"read",reader,id),"");
/** 🧹️ Removes expired messages of the local mailbox. */
export function expireAgentMailboxV1(root:string,nowMs:number):void{
 const folder=join(agentMailboxRootV1(root),"inbox");
 for(const name of agentNamesV1(folder))if((readAgentFileV1<AgentMessageV1>(join(folder,name))?.expiresAtMs??0)<=nowMs)rmSync(join(folder,name),{force:true});
}
