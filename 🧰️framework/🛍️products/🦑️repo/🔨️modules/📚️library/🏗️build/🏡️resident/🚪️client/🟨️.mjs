/** 🚪 Thin client of the resident service: connects, forwards one command, streams its output, and tells the caller to fall back in-process whenever the service cannot answer. */
import {POLICY_V1} from "../📨️protocol/🎚️policy/🟨️.mjs";
import {connect} from "node:net";
import {lstatSync} from "node:fs";
import {dirname} from "node:path";
import {canonicalRootV1,endpointsV1,readServiceKeyV1} from "../📨️protocol/📍️endpoint/🟨️.mjs";
import {createFrameDecoderV1,encodeFrameV1} from "../📨️protocol/🟨️.mjs";
import {mintCapabilityV1} from "../📨️protocol/🔑️capability/🟨️.mjs";
import {agentSessionEnvironmentV1,agentSessionRegistryRootV1,agentSessionStoreV1,currentAgentSessionV1,readAgentSessionTokenV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";

/** 🔐 True when the runtime directory is private and ours; a hijacked predictable path must never receive a capability. */
function trustedDirectory(path){
 try{
  const status=lstatSync(path);
  if(!status.isDirectory())return false;
  if(process.platform==="win32")return true;
  const parent=lstatSync(dirname(path)),uid=process.getuid();
  return status.uid===uid&&(status.mode&0o077)===0&&parent.isDirectory()&&parent.uid===uid&&(parent.mode&0o022)===0;
 }catch{return false;}
}

/** 🪪 The agent identity a client announces: the agent of its agent session, cut to the characters a token may carry. */
export function agentIdV1(session){
 const clean=Array.from(session.agent.id,character=>/^[A-Za-z0-9._:-]$/u.test(character)?character:"_").slice(0,64).join("");
 return clean||"default";
}

/** 🎫 The default token of a local launcher: everything but administration, bound to this worktree and agent, for one minute. A token the service issued for the agent session (kept in the session's private token file) replaces it. */
export function launcherCapabilityV1(key,now=Date.now(),identity={}){
 return mintCapabilityV1(key,[{k:"scope",v:["status","query","run","watch"]},{k:"notAfter",v:now+60000},...(identity.worktree?[{k:"worktree",v:identity.worktree}]:[]),...(identity.agent?[{k:"agent",v:identity.agent}]:[])]);
}

/** 🚪 Forwards one command. Resolves `{handled:false,reason}` when the caller must run the command itself, otherwise `{handled:true,exit}`. */
export function forwardCommandV1(options){
 const{root,command,args,cwd,languages,lane,client="repo",env={},cap,stdout=process.stdout,stderr=process.stderr,environment=process.env,platform=process.platform,deadlineMs,signal,progress=false}=options;
 const runtime=endpointsV1(canonicalRootV1(root),environment,platform),session=options.session??currentAgentSessionV1({environment,worktree:root,...(lane===undefined?{}:{agent:lane,origin:"service"})}),agent=agentIdV1(session);
 return new Promise(resolve=>{
  if(!trustedDirectory(runtime.directory)){resolve({handled:false,reason:"down"});return;}
  let token=cap;
  if(token===undefined)token=readAgentSessionTokenV1(agentSessionStoreV1(agentSessionRegistryRootV1(environment),session.worktree),session.id);
  if(token===undefined){try{token=launcherCapabilityV1(readServiceKeyV1(runtime.key),Date.now(),{worktree:runtime.id,agent});}catch{resolve({handled:false,reason:"key"});return;}}
  const socket=connect(runtime.endpoint);
  let accepted=false,wroteOutput=false,finished=false,welcome,cancelled=false,replyTimer;
  const timing={startedAt:performance.now()};
  const finish=value=>{
   if(finished)return;
   finished=true;
   clearTimeout(replyTimer);
   signal?.removeEventListener("abort",cancel);
   socket.destroy();
   resolve({...value,timing});
  };
  const cancel=()=>{
   if(cancelled||finished)return;
   cancelled=true;
   clearTimeout(replyTimer);
   if(timing.connectedAt===undefined){finish({handled:true,exit:130});return;}
   replyTimer=setTimeout(()=>finish({handled:true,exit:130}),POLICY_V1.cancelReplyMilliseconds);
   socket.write(encodeFrameV1({t:"cancel",id:1}));
  };
  const active=()=>{if(!cancelled)clearTimeout(replyTimer);};
  const lost=reason=>cancelled?{handled:true,exit:130}:accepted||wroteOutput?{handled:true,exit:70,lost:true}:{handled:false,reason};
  const decoder=createFrameDecoderV1({maximumFrameBytes:16<<20,
   onFrame:frame=>{
    if(frame.id!==undefined&&frame.id!==1)return;
    if(["accepted","result","output"].includes(frame.t)&&frame.id!==1){finish(lost("protocol"));return;}
    switch(frame.t){
     case"welcome":welcome=frame;timing.welcomeAt=performance.now();break;
     case"accepted":active();accepted=true;timing.acceptedAt=performance.now();break;
     case"progress":if(progress&&frame.message){const text=frame.message[languages[0]]??Object.values(frame.message)[0];stderr.write(text+"\n");}break;
     case"output":active();wroteOutput=true;(frame.stream==="stderr"?stderr:stdout).write(frame.text??Buffer.from(frame.b64,"base64"));break;
     case"result":timing.resultAt=performance.now();finish({handled:true,exit:frame.exit,served:frame.served,serviceTiming:frame.timing,welcome});break;
     case"refused":{
      if((accepted||wroteOutput)&&frame.retry==="fallback"){finish(lost("protocol"));break;}
      const text=frame.message[languages[0]]??frame.message.en;
      if(frame.retry==="fallback"){finish({handled:false,reason:frame.code});break;}
      stderr.write(text+"\n");finish({handled:true,exit:frame.retry==="later"?75:1,refused:frame.code});break;
     }
     default:break;
    }
   },
   onError:()=>finish(lost("protocol")),
  });
  replyTimer=setTimeout(()=>finish({handled:false,reason:"down"}),POLICY_V1.requestAcceptanceMilliseconds);
  socket.on("connect",()=>{
   if(finished)return;
   clearTimeout(replyTimer);
   timing.connectedAt=performance.now();
   const lines=[encodeFrameV1({t:"hello",v:1,client:{name:client,pid:process.pid,lane:agent},languages,cap:token}),encodeFrameV1({t:"request",id:1,command,args,cwd,env:{...env,...agentSessionEnvironmentV1(session)},...(deadlineMs?{deadlineMs}:{})})];
   replyTimer=setTimeout(()=>finish({handled:true,exit:70,lost:true}),POLICY_V1.requestAcceptanceMilliseconds);
   socket.write(lines.join(""));
  });
  socket.on("data",chunk=>decoder.push(chunk));
  socket.on("end",()=>socket.destroy());
  socket.on("error",error=>finish(lost(error?.code==="ENOENT"||error?.code==="ECONNREFUSED"?"down":"error")));
  socket.on("close",()=>finish(lost("closed")));
  if(signal?.aborted)cancel();else signal?.addEventListener("abort",cancel,{once:true});
 });
}
