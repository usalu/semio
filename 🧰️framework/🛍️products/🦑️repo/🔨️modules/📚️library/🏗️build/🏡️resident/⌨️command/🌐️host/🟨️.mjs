/** ⌨ `repo service host …`: start, status, stop and foreground run of the per-host graph service. */
import {HostUnavailableErrorV1,connectHostV1,requestHostStatusV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {spawnSync} from "node:child_process";
import {spawnHostServiceV1} from "../../🏗️composition/🌐️host/🟨️.mjs";
import {liveServicesV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {stopServiceJobsV1} from "../../🏗️composition/🌐️host/🍎️launchd/🟨️.mjs";
import {consentIdentityV1,probeConsentV1} from "../../🔐️consent/🟨️.mjs";
import {drainTextV1,stopVerdictV1} from "../../🛡️drain/🟦️.ts";
import {renderHostStatusV1} from "./🔭️status/🟨️.mjs";
import {HOST_POLICY_V1,renderTextV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const sleep=milliseconds=>new Promise(resolve=>setTimeout(resolve,milliseconds));

/** ⌨ Runs one host subcommand and returns the process exit code. `runForeground()` runs the service in this process; `command` is the argument vector that does so in a detached child. */
export async function runHostCommandV1({services=liveServicesV1,kill=(pid,signal)=>process.kill(pid,signal),aliveService=pid=>{try{process.kill(pid,0);return true;}catch(error){return error?.code==="EPERM";}},args,languages,implementation,runForeground,command,environment=process.env,platform=process.platform,cwd=process.cwd(),stdout=process.stdout,stderr=process.stderr,signal,policy,probe=probeConsentV1,connect=connectHostV1,requestStatus=requestHostStatusV1,spawn=spawnHostServiceV1,launchctl=(program,list)=>{const result=spawnSync(program,list,{windowsHide:true,encoding:"utf8",timeout:10000});return{status:result.status??1,stdout:result.stdout??""};}}){
 const say=(key,fields)=>{const text=renderTextV1(key,fields,languages);return text?Object.values(text).join("\n"):key;};
 const print=text=>stdout.write(text+"\n"),fail=text=>stderr.write(text+"\n"),sub=args[0];
 const listed=()=>{try{return services({directory:hostEndpointsV1(implementation,environment,platform).directory,root:cwd});}catch{return[];}};
 const statusLimit=policy?.statusReplyMilliseconds??HOST_POLICY_V1.statusReplyMilliseconds;
 const status=(timeoutMilliseconds=statusLimit)=>requestStatus({implementation,root:cwd,environment,platform,signal,timeoutMilliseconds});
 try{switch(sub){
  case"run":return runForeground();
  case"status":return await renderHostStatusV1({args,implementation,status,listed,print,say});
  case"start":{
   const access=await probe(cwd,{platform});
   if(access.state==="denied"||access.state==="waiting"){fail(say("consent-"+access.state,{folder:access.folder,root:cwd,place:access.place??cwd,identity:consentIdentityV1({platform,environment})?.path??"repo"}));return 4;}
   let found;
   try{
    const{socket}=await connect({implementation,root:cwd,environment,platform,spawnService:spawn({command,environment,cwd}),signal,languages,fallback:false,confirm:async({runtime})=>{const current=await status();if(!current||current.t!=="service-status"||current.id!==1||typeof current.instance!=="string"||!current.instance||!Number.isSafeInteger(current.pid)||current.pid<=0||current.implementation!==implementation||current.identity?.implementation!==implementation||current.identity?.root!==runtime.identity.root||current.identity?.state!==runtime.identity.state||current.identity?.tag!==runtime.tag||current.identity?.execution!==runtime.identity.execution||current.identity?.endpoint!==runtime.endpoint||!Array.isArray(current.workspaces)||!Number.isFinite(current.rssMb))throw new HostUnavailableErrorV1("down");found=current;},...policy?{policy}:{}});
    socket.destroy();
   }catch(error){fail(say("host-unavailable",{reason:error instanceof HostUnavailableErrorV1?languages.map(language=>error.notice(language)).join("\n"):String(error?.message??error)}));return 1;}
   print(args.includes("--output=json")||args.includes("--json")?JSON.stringify(found):say("host-started",{pid:found.pid,workspaces:found.workspaces.length,megabytes:found.rssMb}));return 0;
  }
  case"stop":{
   const verdict=stopVerdictV1({clients:listed().flatMap(row=>row.clients??[]),force:args.includes("--force")});
   if(verdict.action==="refuse"){fail(drainTextV1("stopRefused",{count:verdict.clients.length,clients:verdict.clients.join(", ")},languages));return 1;}
   const found=await status(),unload=()=>stopServiceJobsV1({platform,home:environment.HOME,run:launchctl}),pids=[...new Set([...found?[found.pid]:[],...listed().map(row=>row.pid)])];
   if(pids.length===0){unload();print(say("host-down",{}));return 0;}
   if(pids.length>1||!found)print(say("host-stopping-pids",{count:pids.length,pids:pids.join(", ")}));
   for(const pid of pids)try{kill(pid,"SIGTERM");}catch{}
   const deadline=performance.now()+10_000;
   let remaining=deadline-performance.now();
   while(remaining>0){
    if(!pids.some(pid=>aliveService(pid))&&!await status(Math.min(statusLimit,Math.ceil(remaining))))break;
    remaining=deadline-performance.now();
    if(remaining>0)await sleep(Math.min(50,remaining));
    remaining=deadline-performance.now();
   }
   if(remaining<=0)throw new HostUnavailableErrorV1("timeout");
   unload();
   print(say("host-stopped",{}));return 0;
  }
  default:fail(say("host-usage",{}));return 1;
 }}catch(error){
  if(!(error instanceof HostUnavailableErrorV1)||error.reason!=="timeout")throw error;
  fail(say("host-status-timeout",{}));return 1;
 }
}
