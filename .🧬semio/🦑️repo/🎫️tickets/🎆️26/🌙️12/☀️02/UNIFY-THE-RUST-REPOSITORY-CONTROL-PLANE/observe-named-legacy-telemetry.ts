import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const reader=process.argv[2]!;
const modules=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const build=join(modules,"📚️library/🏗️build");
const file=process.argv[3]!;
const options=process.argv.slice(4);
if(options.some(flag=>!/^--(?:memory|seconds)=[1-9][0-9]*$/u.test(flag)&&!/^--platform=(?:linux|darwin|win32)-(?:x64|arm64)$/u.test(flag)))throw Error("Expected declared fleet platform or positive resource options");
const from=(name:string)=>import(pathToFileURL(join(build,name)).href);
const remote="🌐️remote-execution";
const offload=remote+"/🚀️offload";
const checkout=offload+"/🔬️checkout-test";
const operation=offload+"/🛰️remote-operation";
const [status,api,fleet,run,policy,cases,binder,placement,identity,attest,gate]=await Promise.all([
 from(remote+"/🚢️status/🟦️.ts"),from(remote+"/🟦️.ts"),from("🌐️remote-cache/🛰️fleet/🟦️.ts"),
 from(operation+"/⌨️command/🟦️.ts"),from(operation+"/📐️policy/🟦️.ts"),from(checkout+"/📐️policy/🟦️.ts"),
 from(checkout+"/🧭️replica/🟦️.ts"),from(remote+"/🗓️scheduler/⚖️placement/🟦️.ts"),from("🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"),
 import(pathToFileURL(join(modules,"🤝️shared-worktree/🩺️attest/🟦️.ts")).href),
 import(pathToFileURL(join(root,"🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts")).href)
]);
const signal=AbortSignal.timeout(12000);
const machine=identity.readFleetMachineV1(root),replica=binder.fleetCheckoutReplicaV1(root,Date.now,reader);
if(!replica||!machine?.storeRoot)throw Error("Enrolled checkout required");
const store=machine.storeRoot;
const loaded=await status.readRemoteExecutionFleetLoadV1({root,environment:process.env,timeoutMilliseconds:3000,signal});
if(!loaded)throw Error("Scheduler unavailable");
const scheduler=loaded.scheduler.replace(/\/+$/u,"");
const signed=fleet.remoteCacheFetchV1({...process.env,SEMIO_WORKSPACE_ROOT:root},{root,audience:"execution",roleOf:()=>"submit"});
const response=await signed(scheduler+"/status",{signal});
if(!response.ok){await response.body?.cancel();throw Error("Authenticated registration: "+response.status);}
const registered=await response.json();
api.requireRemoteExecutionShapeV1("ServerStatus",registered,"Closed scheduler registration");
const requesterCut=await replica.cut(signal);
if(!requesterCut)throw Error("No bound requester cut");
const rows=loaded.table.machines;
const decision=[];
await gate.storeGateV1.settle(store);
signal.throwIfAborted();
if(gate.storeGateV1.skip(store))throw Error("Fleet store observation unavailable");
for(const worker of registered.workers){
 if(worker.origin===replica.origin)continue;
 const command=run.remoteRunArgumentsV1(["run","--on="+worker.origin,...options,"test-file","--",file]);
 const table=policy.remoteOperationTableV1(),resolved=policy.resolveRemoteOperationV1(table,command.id,command.arguments);
 if(!resolved.ok)throw Error("The authored exact command is not eligible");
 const specification=table.get(command.id).spec;
 const budget=policy.remoteBudgetV1(resolved.row,{seconds:command.seconds??specification.seconds,memoryMegabytes:command.memoryMegabytes??specification.memoryMegabytes});
 const properties=[...cases.checkoutTestPlatformV1(cases.checkoutExecutionHostV1(command.platform),replica.origin,worker.origin),{name:policy.REMOTE_OPERATION_PROPERTY_V1,value:resolved.row.spec.capability}];
 const own=rows.find((item:any)=>item.origin===replica.origin),workerLoad=rows.find((item:any)=>item.origin===worker.origin);
 const required=placement.placementRequiredV1(properties,own?{report:own}:undefined);
 const claim=workerLoad?.claim,width=claim?.width;
 const boundedRoom=worker.running===0?workerLoad?.freeMegabytes??0:Math.min(workerLoad?.freeMegabytes??0,(width?.memory??0)*(width?.perFileMegabytes??0));
 const facts={id:worker.id,name:worker.name,origin:worker.origin,properties:worker.properties,concurrency:worker.concurrency,running:worker.running,
  draining:worker.draining,waiting:claim?.idle===true,refusedUntilMs:0,committedMegabytes:Math.max(0,(workerLoad?.freeMegabytes??0)-boundedRoom)};
 const compatible=placement.placementCompatibleV1({id:"read-only",platform:properties,requester:replica.origin,tried:new Set()},facts,required);
 const load=workerLoad&&workerLoad.ageSeconds<loaded.table.expireSeconds?{report:{...workerLoad,...workerLoad.availableMegabytes===undefined?{}:{need:{availableMegabytes:workerLoad.availableMegabytes}}}} as any:undefined;
 const idleAndClear=worker.running===workerLoad?.worker.running&&claim?.idle===true&&claim?.claimable===true&&claim?.cooldowns?.length===0;
 const operationRoom=placement.placementOperationRoomV1(facts,load,properties);
 const room=idleAndClear&&load!==undefined&&placement.placementHasHeadroomV1(facts,load,Date.now(),budget.memoryMegabytes,undefined,properties);
 const view=compatible?await attest.readAttestationV1(store,worker.origin,signal):undefined;
 const coverage=view?cases.checkoutTestCoversV1(requesterCut,view.cursors):undefined;
 let ready:boolean|null=null,readinessError:string|undefined;
 if(compatible&&idleAndClear&&load!==undefined){
  try{ready=(await replica.peers(undefined,signal,worker.origin)).includes(worker.origin);}
  catch(error){signal.throwIfAborted();readinessError=error instanceof Error?error.message:String(error);}
 }
 decision.push({origin:worker.origin,required,peakMegabytes:budget.memoryMegabytes,compatible,loadAgeSeconds:workerLoad?.ageSeconds??null,
  loadHeadroom:workerLoad?.headroom??null,freeMegabytes:workerLoad?.freeMegabytes??null,availableMegabytes:workerLoad?.availableMegabytes??null,running:worker.running,claim:claim??null,boundedRoom,operationRoom,idleAndClear,room,cutCovered:coverage?.covered??null,
  behind:coverage?.behind??null,ready,readinessError,eligible:compatible&&idleAndClear&&load!==undefined&&boundedRoom>=budget.memoryMegabytes&&ready===true&&coverage?.covered===true});
}
console.log(JSON.stringify({requester:replica.origin,loadExpiresSeconds:loaded.table.expireSeconds,cutOrigins:Object.keys(requesterCut).length,workers:decision},null,2));
