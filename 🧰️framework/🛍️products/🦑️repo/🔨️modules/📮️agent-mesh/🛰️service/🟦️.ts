import {rmSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {AGENT_MESH_V1,admitAgentMessageV1,agentMeshBothV1,agentMeshCanonicalV1,agentMeshProblemV1,agentMessageV1,type AgentAddressV1,type AgentDirectoryV1,type AgentMessageV1,type AgentReceiptV1,type AgentSessionEntryV1} from "../🟦️.ts";
import {agentMailboxRootV1,agentNamesV1,expireAgentMailboxV1,markAgentMessageReadV1,readAgentFileV1,writeAgentFileV1} from "../📬️mailbox/🟦️.ts";
import {fileAgentStoreV1,fleetAgentSigningV1,type AgentSigningV1,type AgentStoreV1} from "../🏪️store/🟦️.ts";
import {localAgentSessionsV1} from "../🧭️sessions/🟦️.ts";

/** 🔌️ What one machine of the mesh works with; tests give two of them one shared store folder. */
export type AgentMeshPortsV1=Readonly<{root:string;self:string;store:AgentStoreV1;signing:AgentSigningV1;now:()=>number;sessions:()=>readonly AgentSessionEntryV1[]}>;
/** 🚨️ A refusal with its text in both languages. */
export class AgentMeshRefusalV1 extends Error{
 readonly code:"rate"|"large"|"identity"|"unknownOrigin";
 constructor(code:"rate"|"large"|"identity"|"unknownOrigin",values:Readonly<Record<string,string|number>>={}){super(agentMeshBothV1(code,values));this.code=code;}
}

const RECORD=/^(\d{13})-/u,stamp=(name:string):number=>Number(RECORD.exec(name)?.[1]??0);
const local=(ports:AgentMeshPortsV1,...parts:string[]):string=>join(agentMailboxRootV1(ports.root),...parts);

/** 📤️ Writes a record into this machine's folder of the store, or keeps it locally until the store answers or it expires. */
async function publish(ports:AgentMeshPortsV1,name:string,text:string,expiresAtMs:number):Promise<"sent"|"kept">{
 if(await ports.store.open())try{ports.store.write(ports.self,name,text);return "sent";}catch{}
 writeAgentFileV1(local(ports,"outbox",name.replaceAll("/","~")),JSON.stringify({name,text,expiresAtMs}));
 return "kept";
}

/** 🔁️ Sends what was kept while the store was away; answers the message ids that expired unsent. */
export async function flushAgentOutboxV1(ports:AgentMeshPortsV1):Promise<string[]>{
 const expired:string[]=[],waiting=agentNamesV1(local(ports,"outbox"));
 if(waiting.length===0)return expired;
 const open=await ports.store.open();
 for(const file of waiting){
  const path=local(ports,"outbox",file),kept=readAgentFileV1<{name:string;text:string;expiresAtMs:number}>(path);
  if(kept===undefined||kept.expiresAtMs<=ports.now()){if(kept?.name.startsWith("commands/"))expired.push(kept.name.slice(-21,-5));rmSync(path,{force:true});continue;}
  if(open)try{ports.store.write(ports.self,kept.name,kept.text);rmSync(path,{force:true});}catch{}
 }
 return expired;
}

/** ✉️ Signs and sends one message of this machine. */
export async function sendAgentMessageV1(ports:AgentMeshPortsV1,input:Readonly<{to:AgentAddressV1;text:string;session:string|null;replyTo?:string;lifetimeMs?:number}>):Promise<Readonly<{state:"sent"|"kept";message:AgentMessageV1}>>{
 const nowMs=ports.now();
 if(input.text.length<1||input.text.length>AGENT_MESH_V1.maximumMessageCharacters)throw new AgentMeshRefusalV1("large",{limit:AGENT_MESH_V1.maximumMessageCharacters});
 if(agentNamesV1(local(ports,"sent")).filter(name=>nowMs-stamp(name)<3_600_000).length>=AGENT_MESH_V1.maximumMessagesPerHour)throw new AgentMeshRefusalV1("rate",{limit:AGENT_MESH_V1.maximumMessagesPerHour});
 if(input.to.origin!=="all"&&await ports.store.open()&&!ports.store.origins().includes(input.to.origin))throw new AgentMeshRefusalV1("unknownOrigin",{origin:input.to.origin});
 const message=agentMessageV1({from:{origin:ports.self,session:input.session},to:input.to,text:input.text,nowMs,...input.replyTo===undefined?{}:{replyTo:input.replyTo},...input.lifetimeMs===undefined?{}:{lifetimeMs:input.lifetimeMs}});
 const signature=ports.signing.sign("submit","agent-message",agentMeshCanonicalV1(message));
 if(signature===undefined)throw new AgentMeshRefusalV1("identity");
 const envelope={command:message,signature};
 if(agentMeshProblemV1("MessageEnvelope",envelope)!==undefined)throw new AgentMeshRefusalV1("large",{limit:AGENT_MESH_V1.maximumMessageCharacters});
 writeAgentFileV1(local(ports,"sent",`${nowMs}-${message.id}`),"");
 return {state:await publish(ports,`commands/${nowMs}-${message.id}.json`,JSON.stringify(envelope),message.expiresAtMs),message};
}

/** 🔑️ Sends a machine a notice that carries a stable key, once: the same key is sent again only when the earlier one expired undelivered. Nothing is sent to a machine that is not live. */
export async function sendKeyedAgentMessageV1(ports:AgentMeshPortsV1,input:Readonly<{to:string;key:string;en:string;de:string;session:string|null}>):Promise<Readonly<{state:"sent"|"already"|"unreachable";id:string|null}>>{
 const path=local(ports,"keys",`${input.to}-${input.key}`),earlier=readAgentFileV1<{id:string;expiresAtMs:number}>(path);
 if(earlier!==undefined&&(earlier.expiresAtMs>ports.now()||(await agentReceiptsV1(ports,earlier.id)).length>0))return {state:"already",id:earlier.id};
 if((await agentDirectoriesV1(ports))?.find(row=>row.origin===input.to)?.state!=="live")return {state:"unreachable",id:null};
 const {message}=await sendAgentMessageV1(ports,{to:{origin:input.to,session:null},text:`${input.en}\n${input.de}`,session:input.session});
 writeAgentFileV1(path,JSON.stringify({id:message.id,expiresAtMs:message.expiresAtMs}));
 return {state:"sent",id:message.id};
}

async function receipt(ports:AgentMeshPortsV1,kind:AgentReceiptV1["kind"],message:AgentMessageV1,session:string|null):Promise<void>{
 const event:AgentReceiptV1={version:1,kind,command:message.id,sender:message.from.origin,by:ports.self,session,atMs:ports.now()};
 const signature=ports.signing.sign("worker","agent-receipt",agentMeshCanonicalV1(event));
 if(signature!==undefined)await publish(ports,`events/${event.atMs}-${message.id}.${kind}.${session??"machine"}.json`,JSON.stringify({event,signature}),event.atMs+AGENT_MESH_V1.keepMs);
}

/** 📥️ Takes every new verified message addressed to this machine into its local mailbox and confirms the delivery; answers how many arrived. */
export async function receiveAgentMessagesV1(ports:AgentMeshPortsV1):Promise<number>{
 if(!await ports.store.open())return 0;
 let arrived=0;
 for(const origin of ports.store.origins())for(const name of ports.store.names(origin,"commands")){
  const nowMs=ports.now(),handled=local(ports,"handled",origin,name);
  if(nowMs-stamp(name)>AGENT_MESH_V1.maximumLifetimeMs||readAgentFileV1(handled)!==undefined)continue;
  let envelope:{command:AgentMessageV1;signature:string};
  try{envelope=JSON.parse(ports.store.read(origin,`commands/${name}`)??"") as typeof envelope;}catch{continue;}
  let verdict:string="malformed";
  if(agentMeshProblemV1("MessageEnvelope",envelope)===undefined&&name.endsWith(`-${envelope.command.id}.json`))verdict=admitAgentMessageV1(envelope.command,origin,ports.self,nowMs);
  if(verdict==="future")continue;
  if(verdict==="take"){
   const verified=await ports.signing.verify(origin,"submit","agent-message",agentMeshCanonicalV1(envelope.command),envelope.signature);
   if(verified===undefined)continue;
   if(!verified)verdict="signature";
   else if(readAgentFileV1(local(ports,"inbox",`${envelope.command.id}.json`))===undefined){writeAgentFileV1(local(ports,"inbox",`${envelope.command.id}.json`),JSON.stringify(envelope.command));arrived++;await receipt(ports,"delivered",envelope.command,null);}
  }
  writeAgentFileV1(handled,JSON.stringify({verdict}));
 }
 return arrived;
}

/** 👁️ Marks a message as read by one reader and tells the sender. */
export async function readAgentMessageV1(ports:AgentMeshPortsV1,message:AgentMessageV1,reader:string):Promise<void>{
 markAgentMessageReadV1(ports.root,reader,message.id);
 await receipt(ports,"read",message,reader);
}

/** 🧾️ The verified delivery and read receipts of one message. */
export async function agentReceiptsV1(ports:AgentMeshPortsV1,id:string):Promise<AgentReceiptV1[]>{
 const found:AgentReceiptV1[]=[];
 if(!await ports.store.open())return found;
 for(const origin of ports.store.origins())for(const name of ports.store.names(origin,"events"))if(name.includes(`-${id}.`)){
  try{
   const envelope=JSON.parse(ports.store.read(origin,`events/${name}`)??"") as {event:AgentReceiptV1;signature:string};
   if(agentMeshProblemV1("ReceiptEnvelope",envelope)===undefined&&envelope.event.by===origin&&envelope.event.command===id&&await ports.signing.verify(origin,"worker","agent-receipt",agentMeshCanonicalV1(envelope.event),envelope.signature)===true)found.push(envelope.event);
  }catch{}
 }
 return found.sort((left,right)=>left.atMs-right.atMs);
}

/** 📇️ Publishes the signed list of this machine's live agent sessions. */
export async function publishAgentDirectoryV1(ports:AgentMeshPortsV1):Promise<boolean>{
 if(!await ports.store.open())return false;
 const directory:AgentDirectoryV1={version:1,origin:ports.self,atMs:ports.now(),sessions:ports.sessions().slice(0,64)};
 const signature=ports.signing.sign("worker","agent-directory",agentMeshCanonicalV1(directory));
 if(signature===undefined||agentMeshProblemV1("DirectoryEnvelope",{directory,signature})!==undefined)return false;
 ports.store.write(ports.self,"directory.json",JSON.stringify({directory,signature}));
 return true;
}

/** 🗂️ One machine of the directory: its verified list, how old it is, and whether it is silent or has never published. */
export type AgentMachineRowV1=Readonly<{origin:string;state:"live"|"silent"|"never";ageMs:number|null;sessions:readonly AgentSessionEntryV1[]}>;
/** 📚️ Every machine of the store with its agent sessions. */
export async function agentDirectoriesV1(ports:AgentMeshPortsV1):Promise<AgentMachineRowV1[]|undefined>{
 if(!await ports.store.open())return undefined;
 return Promise.all(ports.store.origins().map(async(origin):Promise<AgentMachineRowV1>=>{
  const never:AgentMachineRowV1={origin,state:"never",ageMs:null,sessions:[]};
  try{
   const envelope=JSON.parse(ports.store.read(origin,"directory.json")??"") as {directory:AgentDirectoryV1;signature:string};
   if(agentMeshProblemV1("DirectoryEnvelope",envelope)!==undefined||envelope.directory.origin!==origin||await ports.signing.verify(origin,"worker","agent-directory",agentMeshCanonicalV1(envelope.directory),envelope.signature)!==true)return never;
   const ageMs=Math.max(0,ports.now()-envelope.directory.atMs),silent=ageMs>AGENT_MESH_V1.directoryStaleMs;
   return {origin,state:silent?"silent":"live",ageMs,sessions:silent?[]:envelope.directory.sessions};
  }catch{return never;}
 }));
}

/** 🧽️ Removes what this machine wrote and no longer needs: its old store records, old local markers and expired messages. */
export async function cleanAgentMeshV1(ports:AgentMeshPortsV1):Promise<void>{
 const nowMs=ports.now(),old=(name:string)=>nowMs-stamp(name)>AGENT_MESH_V1.keepMs;
 expireAgentMailboxV1(ports.root,nowMs);
 for(const name of agentNamesV1(local(ports,"sent")))if(old(name))rmSync(local(ports,"sent",name),{force:true});
 for(const origin of agentNamesV1(local(ports,"handled")))for(const name of agentNamesV1(local(ports,"handled",origin)))if(old(name))rmSync(local(ports,"handled",origin,name),{force:true});
 if(await ports.store.open())for(const folder of ["commands","events"] as const)for(const name of ports.store.names(ports.self,folder))if(old(name))ports.store.remove(ports.self,`${folder}/${name}`);
}

/** 🏗️ The ports of this checkout on the real fleet store. */
export const agentMeshPortsV1=(root:string,store:string,self:string,environment:Readonly<Record<string,string|undefined>>=process.env):AgentMeshPortsV1=>({root,self,store:fileAgentStoreV1(store),signing:fleetAgentSigningV1(root,store),now:Date.now,sessions:()=>localAgentSessionsV1({root,store,self,environment})});

/** 🛰️ The loop a fleet sidecar runs beside its own work: receive, send what was kept, publish the directory, clean up. A failure is reported and never leaves the loop. */
export async function runAgentMeshServiceV1(ports:AgentMeshPortsV1,signal:AbortSignal,failed:(error:unknown)=>void,wait:number=AGENT_MESH_V1.tickMs):Promise<void>{
 let published=0,cleaned=0;
 while(!signal.aborted){
  try{
   await flushAgentOutboxV1(ports);
   await receiveAgentMessagesV1(ports);
   if(ports.now()-published>=AGENT_MESH_V1.publishMs&&await publishAgentDirectoryV1(ports))published=ports.now();
   if(ports.now()-cleaned>=3_600_000){cleaned=ports.now();await cleanAgentMeshV1(ports);}
  }catch(error){failed(error);}
  await delay(wait,undefined,{signal}).catch(()=>{});
 }
}
