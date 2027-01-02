/** 🚶️ The small program that waits for host capacity in place of a whole command: it loads only the gate, stands in the queue with the request and the arrival time of the ticket, asks the memory warden when the request did, and replaces itself with the front door again once the request is admitted, offering it the grant. Whatever goes wrong here ends in the front door too, which then waits in place and says itself what is wrong.
 * @see ./🟦️.ts */
import {writeSync} from "node:fs";
const[flags,script,...argv]=process.argv.slice(2),environment={...process.env} as Record<string,string|undefined>;for(const used of["SEMIO_HOST_CAPACITY_HANDOVER","SEMIO_HOST_CAPACITY_PLAN"])delete environment[used];
let since:Readonly<Record<string,string>>={};
const back=(extra:Readonly<Record<string,string>>={SEMIO_HOST_QUEUE_OUTSIDE:"off"},ticket="SEMIO_HOST_QUEUE_TICKET"):never=>{const{[ticket]:_,...rest}={...environment,...since,...extra};(process as unknown as {execve:(file:string,args:readonly string[],environment:Readonly<Record<string,string|undefined>>)=>never}).execve(process.execPath,[process.execPath,...JSON.parse(flags!) as string[],script!,...argv],rest);throw Error("The front door did not start / Die Vordertür startete nicht");};
let outputLost=false;
const write=(line:string):void=>{try{writeSync(2,line+"\n");}catch(error){if(["EPIPE","EIO","EBADF"].includes((error as NodeJS.ErrnoException).code??""))outputLost=true;}};
try{
 const[{withHostCapacityV1,hostGrantFileV1},{HOST_OUTSIDE_POLICY_V1,hostCallerGoneV1,hostOutsideRoundV1,hostOutsideTextV1,hostSinceTextV1,hostQueueTicketFromTextV1},{createCapacityControlV1,BUILD_HOST_CAPACITY_POLICY_V1},{systemAncestryV1},{processPidExistsV1},{enterRestartScopeV1,offerRestartCustodiesV1},{resolveHostCapacityLanguageV1}]=await Promise.all([
  import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚶️outside/🟦️.ts"),import("../../🌡️host-capacity/🎛️control/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"),import("../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts"),import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts")]);
 const ticket=hostQueueTicketFromTextV1(environment[HOST_OUTSIDE_POLICY_V1.ticketEnvironment]);
 if(ticket===undefined)back();
 since={[HOST_OUTSIDE_POLICY_V1.sinceEnvironment]:hostSinceTextV1(ticket!),[HOST_OUTSIDE_POLICY_V1.roundEnvironment]:`${hostOutsideRoundV1(environment)+1}.${process.pid}`};
 const{directory,request,arrivedAtMs,session,warden}=ticket!,readWarden=warden===true?(await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1:undefined,language=resolveHostCapacityLanguageV1(environment),line=systemAncestryV1(),requester=Number.parseInt(environment.SEMIO_HOST_CAPACITY_REQUESTER??"",10),caller=line[0]?.pid===requester?line[1]:line[0],livedAtStart=caller!==undefined&&caller.pid>1;
 let stopCode:number|undefined;
 for(const[name,code]of[["SIGINT",130],["SIGTERM",143]]as const)process.once(name,()=>{stopCode??=code;});
 const waiting=createCapacityControlV1(),abandoned=new AbortController(),signal=AbortSignal.any([waiting.control.signal,abandoned.signal]);
 let goneSince:number|undefined,askedAt=-Infinity;
 const watch=setInterval(()=>{
  if(!livedAtStart||processPidExistsV1(caller!.pid)){goneSince=undefined;return;}
  goneSince??=Date.now();const goneMilliseconds=Date.now()-goneSince;
  if(goneMilliseconds>=HOST_OUTSIDE_POLICY_V1.callerGoneMilliseconds&&!outputLost&&Date.now()-askedAt>=HOST_OUTSIDE_POLICY_V1.callerNoticeMilliseconds){askedAt=Date.now();write(hostOutsideTextV1(language,"abandoned",{operation:request.operation,seconds:Math.round(goneMilliseconds/1000)}));}
  if(hostCallerGoneV1({livedAtStart,goneMilliseconds,outputLost}))abandoned.abort(Error("caller gone"));
 },HOST_OUTSIDE_POLICY_V1.callerPollMilliseconds);
 const admitted=Symbol("admitted"),leave=enterRestartScopeV1(true);let path:string|undefined;
 try{await withHostCapacityV1({directory,policy:BUILD_HOST_CAPACITY_POLICY_V1,request:{...request,queuedSinceMs:arrivedAtMs},...session===undefined?{}:{session},...readWarden===undefined?{}:{warden:()=>readWarden(directory)},environment,control:{...waiting.control,signal},write,park:error=>error===admitted},async handle=>{path=hostGrantFileV1(directory,handle.id);throw admitted;});}
 catch(error){
  if(abandoned.signal.aborted)process.exit(HOST_OUTSIDE_POLICY_V1.abandonedExitCode);
  if(waiting.control.signal.aborted)process.exit(stopCode??130);
  if(error!==admitted)back();
 }finally{clearInterval(watch);leave();}
 const offer=await offerRestartCustodiesV1(environment);
 if(waiting.control.signal.aborted)process.exit(stopCode??130);
 back({...offer,...path===undefined?{}:{[HOST_OUTSIDE_POLICY_V1.offerEnvironment]:path}});
}catch(error){write(String((error as Error)?.message??error));back();}
