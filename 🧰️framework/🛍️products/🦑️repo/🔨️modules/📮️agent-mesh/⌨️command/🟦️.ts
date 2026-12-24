import {resolveLanguageV1} from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {writeResultLineV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
import {readFleetMachineV1} from "../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {agentMeshBothV1,agentMeshTextV1,frameAgentMessageV1,parseAgentAddressV1,type AgentMeshLanguageV1} from "../🟦️.ts";
import {agentReaderV1,unreadAgentMessagesV1} from "../📬️mailbox/🟦️.ts";
import {agentDirectoriesV1,agentMeshPortsV1,agentReceiptsV1,flushAgentOutboxV1,publishAgentDirectoryV1,readAgentMessageV1,receiveAgentMessagesV1,runAgentMeshServiceV1,sendAgentMessageV1,sendKeyedAgentMessageV1,type AgentMeshPortsV1} from "../🛰️service/🟦️.ts";

const HOOKS:Readonly<Record<string,string>>={start:"SessionStart",prompt:"UserPromptSubmit",tool:"PostToolUse"};
const option=(args:readonly string[],name:string):string|undefined=>args.find(argument=>argument.startsWith(`${name}=`))?.slice(name.length+1);

/** 🪝️ What a client hook adds to a session: the unread messages in their frame, marked as read; nothing when there is none. */
export async function agentHookOutputV1(ports:AgentMeshPortsV1,event:string,reader:string):Promise<string|undefined>{
 const messages=unreadAgentMessagesV1(ports.root,ports.self,reader,ports.now()).slice(0,3);
 if(HOOKS[event]===undefined||messages.length===0)return undefined;
 const additionalContext=messages.map(message=>`${frameAgentMessageV1(message,"en")}\n${frameAgentMessageV1(message,"de")}`).join("\n").slice(0,9000);
 for(const message of messages)await readAgentMessageV1(ports,message,reader);
 return JSON.stringify({hookSpecificOutput:{hookEventName:HOOKS[event],additionalContext}});
}

/** ▶️ Runs `repo fleet agents list|send|inbox|status|hook|service`; `args` starts after `agents`. */
export async function runFleetAgentsCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,given?:AgentMeshPortsV1,input:()=>Promise<string>=()=>Bun.stdin.text()):Promise<number>{
 const verb=args[0],machine=given===undefined?readFleetMachineV1(root):undefined;
 if(verb==="hook"){
  try{
   const ports=given??(machine?.storeRoot===undefined?undefined:agentMeshPortsV1(root,machine.storeRoot,machine.originId,environment));
   if(ports===undefined)return 0;
   const stated=JSON.parse(await input()||"{}") as {session_id?:string},output=await agentHookOutputV1(ports,args[1]??"",stated.session_id??agentReaderV1(environment));
   if(output!==undefined)write(output);
  }catch{}
  return 0;
 }
 const language:AgentMeshLanguageV1=resolveLanguageV1(["en","de"] as const,args,environment).language,json=args.includes("--json");
 const words=args.slice(1).filter((argument,at,all)=>!argument.startsWith("--")&&all[at-1]!=="--language");
 const ports=given??(machine?.storeRoot===undefined?undefined:agentMeshPortsV1(root,machine.storeRoot,machine.originId,environment));
 if(ports===undefined){write(agentMeshTextV1(language,"identity"));return 2;}
 const reader=agentReaderV1(environment);
 try{
  if(verb==="list"){
   const rows=await agentDirectoriesV1(ports);
   if(rows===undefined){write(agentMeshTextV1(language,"kept",{id:"-"}));return 1;}
   if(json)write(JSON.stringify(rows));
   else for(const row of rows){
    if(row.state==="never")write(agentMeshTextV1(language,"never",{origin:row.origin}));
    else if(row.state==="silent")write(agentMeshTextV1(language,"silent",{origin:row.origin,minutes:Math.round(row.ageMs!/60_000)}));
    else if(row.sessions.length===0)write(agentMeshTextV1(language,"idle",{origin:row.origin}));
    else for(const session of row.sessions)write(`${row.origin}/${session.id}  ${session.client}  ${session.state}  ${Math.round((ports.now()-session.lastActivityMs)/60_000)} min  ${session.title??""}`.trimEnd());
   }
   return 0;
  }
  if(verb==="send"&&option(args,"--notice")!==undefined){
   const to=option(args,"--to")??"",key=option(args,"--notice")!,en=option(args,"--en")??"",de=option(args,"--de")??"";
   if(!/^[a-f0-9]{16}$/u.test(key)||parseAgentAddressV1(to)===undefined||to==="all"||to.includes("/")||en===""||de===""){write(agentMeshTextV1(language,"usage"));return 2;}
   const sent=await sendKeyedAgentMessageV1(ports,{to,key,en,de,session:reader==="person"?null:reader});
   write(json?JSON.stringify(sent):agentMeshTextV1(language,sent.state==="unreachable"?"unreachable":"sent",{id:sent.id??"-",to}));
   return sent.state==="unreachable"?4:0;
  }
  if(verb==="send"){
   const to=parseAgentAddressV1(words[0]??""),text=words.length===2&&words[1]==="-"?(await input()).trim():words.slice(1).join(" ");
   if(to===undefined||text===""){write(agentMeshTextV1(language,"usage"));return 2;}
   const replyTo=option(args,"--reply-to"),hours=Number(option(args,"--hours")??NaN);
   const sent=await sendAgentMessageV1(ports,{to,text,session:reader==="person"?null:reader,...replyTo===undefined?{}:{replyTo},...hours>0?{lifetimeMs:hours*3_600_000}:{}});
   write(json?JSON.stringify({state:sent.state,id:sent.message.id}):agentMeshTextV1(language,sent.state,{id:sent.message.id,to:words[0]!}));
   return sent.state==="sent"?0:3;
  }
  if(verb==="inbox"){
   for(const id of await flushAgentOutboxV1(ports))write(agentMeshTextV1(language,"expired",{id}));
   await receiveAgentMessagesV1(ports);
   const messages=unreadAgentMessagesV1(root,ports.self,reader,ports.now(),args.includes("--all")).slice(0,20);
   if(json)write(JSON.stringify(messages.map(message=>({id:message.id,from:message.from,framed:frameAgentMessageV1(message,language)}))));
   else if(messages.length===0)write(agentMeshTextV1(language,"empty"));
   else for(const message of messages)write(frameAgentMessageV1(message,language));
   for(const message of messages)await readAgentMessageV1(ports,message,reader);
   return 0;
  }
  if(verb==="status"&&/^[a-f0-9]{16}$/u.test(words[0]??"")){
   const receipts=await agentReceiptsV1(ports,words[0]!);
   write(json?JSON.stringify(receipts):receipts.map(receipt=>`${receipt.kind}  ${receipt.by}/${receipt.session??"-"}  ${new Date(receipt.atMs).toISOString()}`).join("\n")||agentMeshTextV1(language,"empty"));
   return 0;
  }
  if(verb==="service"){
   if(!args.includes("--watch")){await flushAgentOutboxV1(ports);await receiveAgentMessagesV1(ports);await publishAgentDirectoryV1(ports);return 0;}
   const abort=new AbortController();
   for(const name of ["SIGTERM","SIGINT"] as const)process.once(name,()=>abort.abort());
   await runAgentMeshServiceV1(ports,abort.signal,error=>write(String(error)));
   return 0;
  }
  write(agentMeshTextV1(language,"usage"));
  return 2;
 }catch(error){write(error instanceof Error?error.message:agentMeshBothV1("usage"));return 1;}
}
