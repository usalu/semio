import{randomBytes}from"node:crypto";
import{lstatSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import policySchema from"../🧬️schema/🔣️.json"with{type:"json"};
import stampSchema from"../../🧬️schema/🔣️.json"with{type:"json"};
const policy=policySchema.$defs.Policy.const,restartExitCode=stampSchema.$defs.Protocol.const.exitCode;
/** 🪢️ The variable that names the process between a supervisor and its worker, as `supervisor>relay` (process ids). It stands here and not in the schema, because the native program has the schema compiled in. */
export const RESTART_RELAY_ENVIRONMENT_V1="SEMIO_STALE_REEXEC_RELAY";
/** 🛰️ The supervision this process runs under: the process that started it keeps the restart loop (one worker at a time, never a chain), and it is only this process's own parent when the pid in the token is the actual parent, so a command a worker started on its own cannot answer to a supervisor that is not its parent. A door role between the two (`relaySupervisionV1`) names itself as the relay, and then the worker is the one whose actual parent is that relay. `pid` is the process that keeps the loop, whoever stands between. */
export function supervisionOfV1(environment,parentPid=process.ppid){
 const token=environment[policy.supervisorEnvironment],channel=environment[policy.channelEnvironment];
 if(typeof token!=="string"||typeof channel!=="string")return undefined;
 const[pid,nonce]=token.split(".");
 const supervisor=Number.parseInt(pid,10);
 return(supervisor===parentPid||environment[RESTART_RELAY_ENVIRONMENT_V1]===supervisor+">"+parentPid)&&/^[0-9a-f]{32}$/u.test(nonce??"")?{channel,nonce,pid:supervisor}:undefined;
}
/** 🪢️ The environment a process that only stands between a supervisor and its worker gives the worker: when this process is supervised itself it names itself as the relay, so the worker asks the supervisor for its replacement and ends, instead of staying loaded as the supervisor of a second door below it; without a supervisor of its own it passes the environment on unchanged. */
export function relaySupervisionV1(environment,parentPid=process.ppid,pid=process.pid){
 const supervision=supervisionOfV1(environment,parentPid);
 return supervision===undefined?environment:{...environment,[RESTART_RELAY_ENVIRONMENT_V1]:supervision.pid+">"+pid};
}
const stringsOf=value=>Array.isArray(value)&&value.every(item=>typeof item==="string");
function requestOf(text,nonce,child){
 let row;try{row=JSON.parse(text);}catch{return undefined;}
 if(!row||row.version!==1||row.nonce!==nonce||!Number.isInteger(row.pid)||(child!==undefined&&row.pid!==child)||!stringsOf(row.argv)||row.argv.length<2)return undefined;
 if(!row.environment||typeof row.environment!=="object"||Array.isArray(row.environment)||Object.entries(row.environment).some(([key,value])=>!key.startsWith("SEMIO_")||typeof value!=="string"))return undefined;
 return{argv:row.argv,environment:row.environment};
}
/** 📥️ Takes the replacement request a worker left in its channel (and removes the file): only a request that carries the nonce of this supervisor, the pid of the worker it started (when the supervisor knows it) and the declared shape counts. */
export function takeReplacementRequestV1(channel,nonce,child){
 try{const row=lstatSync(channel);if(!row.isFile()||row.size>policy.maximumRequestBytes)return undefined;return requestOf(readFileSync(channel,"utf8"),nonce,child);}catch{return undefined;}finally{try{rmSync(channel,{force:true});}catch{}}
}
/** 📤️ Asks the supervisor that started this worker for the replacement: the worker then ends with the restart exit code and holds nothing while the replacement starts. */
export function requestReplacementV1(supervision,argv,delta){
 const environment=Object.fromEntries(Object.entries(delta).filter(([key,value])=>typeof value==="string"&&key.startsWith("SEMIO_")));
 writeFileSync(supervision.channel,JSON.stringify({version:1,nonce:supervision.nonce,pid:process.pid,argv,environment}),{mode:0o600});
}
/** 🧼️ The environment a replacement starts with: the variables the failed worker inherited from its sealed front door (partition pin, its root and digest, the door digest) name the implementation that asked for the restart, so a replacement that inherited them would take the pinned group of the door that failed instead of the current implementation and ask for the same restart again, one nested door and loader per attempt; dropped, the replacement is a fresh outermost start that the sealed door may promote.
 * @see ../🧬️schema/🔣️.json `replacementUnset` */
export function replacementEnvironmentV1(environment){const next={...environment};for(const name of policy.replacementUnset)delete next[name];return next;}
/** 🔁️ Runs one command as the supervisor of its workers: every worker starts with this process as its parent and the supervision in its environment, and a worker that ends with the restart exit code after leaving a request is replaced by the next one, started from the command line and the environment the request names. This is the one restart loop of the process chain, so a door that starts its worker through a trampoline is supervised by the trampoline and the chain never grows however often the implementation changes; `run(argv,environment)` starts one worker and answers its exit code, the answer of the last worker is the answer of the command.
 * @see ../🟨️.mjs `superviseReplacementsV1` the same loop for a command that has no trampoline */
export async function superviseWorkersV1({argv,environment,run,channelRoot=tmpdir()}){
 const nonce=randomBytes(policy.nonceBytes).toString("hex"),channel=join(channelRoot,policy.channelPrefix+process.pid+"-"+nonce.slice(0,8)+policy.channelSuffix);
 let current={...environment},args=argv,first=true;
 try{for(;;){
  const code=await run(args,{...first?current:replacementEnvironmentV1(current),[policy.supervisorEnvironment]:process.pid+"."+nonce,[policy.channelEnvironment]:channel});
  first=false;
  const request=code===restartExitCode?takeReplacementRequestV1(channel,nonce):undefined;
  if(!request)return code;
  args=request.argv.slice(2);current={...current,...request.environment};
 }}finally{try{rmSync(channel,{force:true});}catch{}}
}
