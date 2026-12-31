import{appendFileSync}from"node:fs";
import{join}from"node:path";
import{verifiedSealedBlockedLocationV1}from"../../📊️status/blocked.ts";
import{stageParallelOnHostV1}from"../../🔁️promoter/🎟️capacity/⚡️parallel/🟦️.ts";
import{capturedLoaderArgumentsV1}from"../../../📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs";
import{repositoryCommandMemoryCappedV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
import{acquirePartitionGroupV1,partitionGroupDigestV1,partitionUnusableV1,partitionUsableV1,partitionGroupV1,pinPartitionCandidateV1,releasePartitionPinV1,type PartitionGroupV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{leaseGroupPointerV1,rebuildSealedReceiptV1,restoreSealedPointerV1,type SealedResolutionV1,type SealedStagedV1}from"../../📤️promotion/🟦️.ts";
import{createNxAuthorizerReadSessionV1,releaseNxAuthorizerReadSessionV1,NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1,type NxAuthorizerReadSessionV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{runSealedDoorV1,type SealedDoorNotStartedV1}from"../../🚦️trampoline/🚀️launch/🟦️.ts";
import{readSealedLoaderV1,readSealedPointerV1,sealedEntryOfV1,sealedErrorTextV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1,type SealedEntryV1,type SealedPointerV1,type SealedPolicyV1}from"../../🟦️.ts";
import{sealedCommitFailureOfV1,sealedRestageableV1,sealedCommitVerdictV1,sealedNotRunOfDoorV1,sealedNotRunOfGroupV1,type SealedNotRunV1,sealedRollbackTextKeyV1,sealedVerifyCommandV1,type SealedStageOutcomeV1,type SealedTestedRecordV1,type SealedVerdictReasonV1}from"../🟦️.ts";

/** 🔌️ What a verified promotion needs from its environment; a test replaces any of it. */
export interface VerifiedPromotionDepsV1{
 readonly root:string;readonly door:string;readonly kernels:readonly string[];readonly argv:readonly string[];readonly environment:NodeJS.ProcessEnv;readonly say:(text:string)=>void;
 readonly policy?:SealedPolicyV1;readonly now?:()=>number;readonly parallel?:number;readonly segmented?:()=>boolean;readonly signal?:AbortSignal;
 readonly stage:(entry:string,generation:NxAuthorizerReadSessionV1)=>Promise<SealedResolutionV1|Readonly<{status:string;pointer:Readonly<{digest:string}>}>>;
 readonly commit:(entry:string,staged:SealedStagedV1,tested:Readonly<Record<string,unknown>>|null)=>Promise<SealedStagedV1>;
 readonly discard:(entry:string,staged:SealedStagedV1)=>unknown;
 readonly run?:(candidate:Readonly<{store:SealedEntryV1;pointer:SealedPointerV1;pin?:string;pinned?:string;pinRoot?:string}>)=>Promise<number|SealedNotRunV1>;
}

const deferredV1=(error:unknown):boolean=>(error as{code?:string}|null)?.code==="SEMIO_PUBLICATION_DEFERRED";
const compactStageV1=(value:SealedResolutionV1):SealedStagedV1=>{const {text,loader,...metadata}=value;return metadata;};

const outcomeOfV1=(status:string):SealedStageOutcomeV1=>status==="staged"?"staged":status==="blocked"||status==="unstable"?status:status==="load-timeout"?"load-timeout":status==="busy"||status==="no-lock"?"lock-timeout":"current";

/** 🏃️ Runs the start that asked for a verified promotion against the candidate group: the sealed door of the candidate (started by the one shared launcher), the candidate group pinned for it when there is one, and nested starts in `sealed` mode (a nested start must never promote). The status of the child; `undefined` when it could not start or did not end in time. */
export function runCandidateDoorV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv,policy:SealedPolicyV1,candidate:Readonly<{store:SealedEntryV1;pointer:SealedPointerV1;pin?:string;pinned?:string;pinRoot?:string}>):Promise<number|SealedNotRunV1>{
 const loader=readSealedLoaderV1(candidate.store,candidate.pointer);
 if(loader===undefined)return Promise.resolve({stage:"candidate-loader",kind:"loader-missing",line:candidate.store.entry});
 let readsGraph=false;try{readsGraph=repositoryCommandMemoryCappedV1(argv[0]==="repo"?argv.slice(1):argv,environment);}catch{}
 let detail:SealedDoorNotStartedV1|undefined;
 return runSealedDoorV1({onNotStarted:value=>{detail=value;},launch:capturedLoaderArgumentsV1(loader,[candidate.pointer.digest,"--semio-role=door",...argv],candidate.store.directory),snapshotPath:candidate.store.snapshot(candidate.pointer.digest),root,environment,readsGraph,...candidate.pin!==undefined&&candidate.pinned!==undefined?{pin:candidate.pin,pinned:candidate.pinned,...candidate.pinRoot!==undefined?{pinRoot:candidate.pinRoot}:{}}:{},overrides:{[policy.modeVariable]:"sealed"},startReportMilliseconds:policy.startReportMilliseconds,timeoutMilliseconds:policy.promotion.verify.maximumMilliseconds}).then(status=>status??sealedNotRunOfDoorV1(detail??{stage:"spawn",exit:null,signal:null,error:"",line:""}));
}

/** 🧪️ Promotes with testing before sealing: every entry (the door and each kernel) is staged as an inert candidate, the start that asked for the promotion runs against the candidate group when it is a test operation of the policy, and only a green run moves the pointers (kernels, then door, then the group); any refusal, a failed run, a peer that promoted meanwhile or a failure while committing moves none, or puts back the pointers it moved. A publication that did not get its memory is no verdict on the content: it moves nothing, records nothing and leaves as that refusal (`SEMIO_PUBLICATION_DEFERRED`). The promotion record of the door says what was tested. Answers the exit status of the start.
 * @see ../🟦️.ts the decision, ../../📤️promotion/🟦️.ts the staging and the commit, ../🧪️tests/🟦️.ts */
export async function promoteVerifiedV1(deps:VerifiedPromotionDepsV1):Promise<number>{
 const policy=deps.policy??sealedPolicyV1,now=deps.now??Date.now,languages=sealedLanguagesV1(deps.environment,policy),entries=[deps.door,...deps.kernels],say=(key:string,values:Readonly<Record<string,string|number>>)=>deps.say(sealedTextV1(languages,key,values,policy)+"\n");
 const store=(entry:string)=>sealedEntryOfV1(deps.root,entry,policy),staged=new Map<string,SealedStagedV1>(),outcomes:SealedStageOutcomeV1[]=[],statuses=new Map<string,string>();
 const discardAll=async()=>{for(const[entry,value] of staged)try{await deps.discard(entry,value);}catch{}};
 const command=sealedVerifyCommandV1(deps.argv,policy),label=(command??[]).join(" ");
 const pointerOf=(entry:string):SealedPointerV1|undefined=>staged.get(entry)?.pointer??readSealedPointerV1(store(entry));
 const maximumGenerationBytes=NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1,generation=createNxAuthorizerReadSessionV1(maximumGenerationBytes);
 const staging=async(entry:string)=>{if(deps.segmented?.()!==true)return deps.stage(entry,generation);const section=createNxAuthorizerReadSessionV1(maximumGenerationBytes);try{const result=await deps.stage(entry,section);if(section.exhausted())throw Error("authorizer generation byte budget exhausted");return result;}finally{releaseNxAuthorizerReadSessionV1(section);}};
 let exitCode:number|null=null,ran=false,milliseconds=0,candidate:PartitionGroupV1|undefined,pin:string|undefined,ready=false,notRun:SealedNotRunV1|undefined;
 const results:({status:string;result?:SealedStagedV1;error?:unknown}|undefined)[]=entries.map(()=>undefined);let next=0,stopped=false;
 await Promise.all(Array.from({length:Math.min(entries.length,deps.environment.SEMIO_HOST_CAPACITY_GRANT!==undefined?1:deps.parallel??stageParallelOnHostV1(policy,deps.environment))},async()=>{
  while(!stopped&&next<entries.length){
   const index=next++,entry=entries[index]!;
   try{deps.signal?.throwIfAborted();const result=await staging(entry);results[index]={status:result.status,result:compactStageV1(result as SealedResolutionV1)};if(outcomeOfV1(result.status)==="blocked")stopped=true;}
   catch(error){results[index]={status:"blocked",error};stopped=true;}
  }
 }));
 for(const [index,row] of results.entries()){
  if(row===undefined)break;const entry=entries[index]!;
  if(row.error!==undefined){if(deferredV1(row.error))throw row.error;deps.say(sealedErrorTextV1(row.error,languages)+"\n");outcomes.push("blocked");statuses.set(entry,"blocked");break;}
  statuses.set(entry,row.status);outcomes.push(outcomeOfV1(row.status));if(row.status==="staged")staged.set(entry,row.result!);
 }
 for(const [index,row] of results.entries())if(row?.status==="staged"&&row.result!==undefined&&!staged.has(entries[index]!)){try{await deps.discard(entries[index]!,row.result);}catch{}}
 if(generation.exhausted())outcomes.push("blocked");
 const refused=outcomes.some(value=>value==="blocked"||value==="unstable"||value==="lock-timeout"||value==="load-timeout");
 let door:SealedPointerV1|undefined;
 const leases=new Map<string,()=>void>();
 const secure=(path:string,pointer:SealedPointerV1|undefined)=>{if(pointer===undefined||staged.has(path))return;const key=path+"@"+pointer.digest;if(!leases.has(key))leases.set(key,leaseGroupPointerV1(store(path),pointer,now()));rebuildSealedReceiptV1(store(path),pointer,now());};
 const assemble=()=>{for(const path of entries)secure(path,pointerOf(path));door=refused?undefined:pointerOf(deps.door);const kernels=refused?[]:deps.kernels.map(pointerOf);ready=false;candidate=undefined;if(door!==undefined&&kernels.every(Boolean)){ready=true;if(kernels.length>0)candidate=partitionGroupV1(door,kernels as SealedPointerV1[]);}};
 assemble();
 for(let repairs=0;;repairs++){
  if(!ready||candidate===undefined)break;
  pin=pinPartitionCandidateV1(deps.root,candidate,policy);if(pin!==undefined)break;
  const unusable=partitionUnusableV1(deps.root,candidate,policy);if(unusable===undefined)break;
  if(repairs>=policy.promotion.verify.restageAttempts||!sealedRestageableV1(unusable.kind)||!entries.includes(unusable.entry)){notRun=sealedNotRunOfGroupV1(unusable);break;}
  try{const again=await staging(unusable.entry),old=staged.get(unusable.entry);statuses.set(unusable.entry,again.status);if(again.status==="staged"){if(old!==undefined&&old.pointer.digest!==again.pointer.digest)try{await deps.discard(unusable.entry,old);}catch{}staged.set(unusable.entry,compactStageV1(again as SealedResolutionV1));}else if(again.status!=="current"&&again.status!=="fresh"&&again.status!=="refreshed"){notRun=sealedNotRunOfGroupV1(unusable);break;}}
  catch(error){if(deferredV1(error)){await discardAll();for(const release of leases.values())release();throw error;}if(generation.exhausted()){outcomes.push("blocked");ready=false;}notRun=sealedNotRunOfGroupV1(unusable);break;}
  if(generation.exhausted()){outcomes.push("blocked");ready=false;break;}
  assemble();
 }
 if(deps.signal?.aborted){outcomes.push("blocked");ready=false;}
 generation.files.clear();generation.listings.clear();generation.kinds.clear();
 if(command!==undefined&&ready&&door!==undefined){
  if(candidate===undefined||pin!==undefined){
   say("verifying",{digest:door.digest.slice(0,12),command:label});
   const started=now(),answer=await(deps.run??((target)=>runCandidateDoorV1(deps.root,deps.argv,deps.environment,policy,target)))({store:store(deps.door),pointer:door,...(pin!==undefined&&candidate!==undefined?{pin,pinned:partitionGroupDigestV1(candidate)}:{})});
   if(typeof answer==="number")exitCode=answer;else notRun=answer;
   ran=exitCode!==null;milliseconds=now()-started;
  }
 }
 if(deps.signal?.aborted)outcomes.push("blocked");
 if(!refused&&!ready)outcomes.push("blocked");
 const verdict=sealedCommitVerdictV1(outcomes,{required:command!==undefined,ran,exitCode});
 const record=(digest:string,action:"commit"|"rollback",reason:SealedTestedRecordV1["reason"])=>{
  const blocked=action==="rollback"&&reason==="blocked"?outcomes.indexOf("blocked"):-1;
  const stagedDoor=staged.get(deps.door),retainedDoor=stagedDoor===undefined?pointerOf(deps.door)?.digest:stagedDoor.basedOn??undefined;
  const members=entries.map((entry,index)=>{
   const digest=pointerOf(entry)?.digest??"",outcome=outcomes[index]??"blocked",stage=results[index];
   const blockedLocation=retainedDoor!==undefined&&index===blocked&&stage?.status==="blocked"&&digest!==""&&stage.result?.pointer.digest===digest
    ?verifiedSealedBlockedLocationV1(deps.root,stage.result?.rows?.slice(0,policy.shownBlockedRows)??[]):undefined;
   return {entry,digest,outcome,...blockedLocation===undefined?{}:{blockedLocation}};
  });
  const line:SealedTestedRecordV1={atMs:now(),digest,verdict:action,reason,...retainedDoor===undefined||members[blocked]?.blockedLocation===undefined?{}:{blockedAgainst:retainedDoor},...reason==="tests-not-run"&&notRun!==undefined?{notRun}:{},tested:command===undefined?null:{command,exitCode,milliseconds},entries:members};
  try{appendFileSync(join(store(deps.door).directory,"verifications.jsonl"),JSON.stringify(line)+"\n");}catch{}
  return line;
 };
 const releasePin=()=>{if(pin!==undefined)try{releasePartitionPinV1(deps.root,pin,policy);}catch{}for(const release of leases.values())try{release();}catch{}leases.clear();};
 const doorDigest=(deps.door&&pointerOf(deps.door)?.digest)||"";
 if(verdict.action==="rollback"){
  releasePin();await discardAll();record(doorDigest,"rollback",verdict.reason);
  const current=readSealedPointerV1(store(deps.door));
  say(sealedRollbackTextKeyV1(verdict.reason),{digest:(current?.digest??"-").slice(0,12),stage:notRun?.stage??"-",kind:notRun?.kind??"-",line:notRun?.line??"-",command:label,status:exitCode??"-"});
  return exitCode!==null&&exitCode!==0?exitCode:1;
 }
 const before=new Map<string,SealedPointerV1|undefined>(),committed:string[]=[],tested=command===undefined?null:{command,exitCode,milliseconds,group:candidate===undefined?null:partitionGroupDigestV1(candidate)};
 const oneLine=(text:string):string=>text.replace(/\s+/gu," ").trim().slice(0,300)||"-";
 const rollBack=async(reason:SealedVerdictReasonV1,detail:string="-")=>{for(const entry of committed)restoreSealedPointerV1(store(entry),before.get(entry));releasePin();await discardAll();record(doorDigest,"rollback",reason);say(sealedRollbackTextKeyV1(reason),{digest:(before.get(deps.door)?.digest??"-").slice(0,12),detail});return 1;};
 for(const entry of[...deps.kernels,deps.door]){
  if(deps.signal?.aborted)return await rollBack("commit-failed","cancelled");
  const value=staged.get(entry);if(!value)continue;
  before.set(entry,readSealedPointerV1(store(entry)));
  let done:SealedStagedV1;try{done=await deps.commit(entry,value,tested);}catch(error){const text=sealedErrorTextV1(error,languages);deps.say(text+"\n");return await rollBack("commit-failed",oneLine(text));}
  if(done.status!=="promoted")return await rollBack(sealedCommitFailureOfV1(done.status));
  committed.push(entry);
 }
 if(deps.signal?.aborted)return await rollBack("commit-failed","cancelled");
 if(deps.kernels.length>0&&candidate!==undefined){
  const committedGroup=()=>{const head=readSealedPointerV1(store(deps.door)),tail=deps.kernels.map(entry=>readSealedPointerV1(store(entry)));return head!==undefined&&tail.every(Boolean)?partitionGroupV1(head,tail as SealedPointerV1[]):undefined;};
  let group=committedGroup();
  for(let repairs=0;group!==undefined;repairs++){
   for(const path of entries)secure(path,readSealedPointerV1(store(path)));
   const unusable=partitionUnusableV1(deps.root,group,policy);if(unusable===undefined||repairs>=policy.promotion.verify.restageAttempts||!(sealedRestageableV1(unusable.kind)||unusable.kind==="trees-incoherent")||!entries.includes(unusable.entry))break;
   const target=unusable.kind==="trees-incoherent"&&repairs%2===1?deps.door:unusable.entry;
   const repair=createNxAuthorizerReadSessionV1(maximumGenerationBytes);
   try{
    const again=await deps.stage(target,repair);
    if(repair.exhausted())return await rollBack("group-failed","authorizer generation byte budget exhausted");
    if(again.status==="staged"){
     if(!before.has(target))before.set(target,readSealedPointerV1(store(target)));
     const done=await deps.commit(target,compactStageV1(again as SealedResolutionV1),tested);
     if(done.status!=="promoted")break;
     if(!committed.includes(target))committed.push(target);
    }
   }catch(error){if(deferredV1(error)){for(const entry of committed)restoreSealedPointerV1(store(entry),before.get(entry));releasePin();await discardAll();throw error;}if(deps.signal?.aborted)return await rollBack("group-failed","cancelled");if(repair.exhausted())return await rollBack("group-failed","authorizer generation byte budget exhausted");break;}
   if(deps.signal?.aborted)return await rollBack("group-failed","cancelled");
   group=committedGroup();
  }
  if(deps.signal?.aborted)return await rollBack("group-failed","cancelled");
  const admitted=group!==undefined&&partitionUsableV1(deps.root,group,policy)?group:candidate;
  try{const admission=acquirePartitionGroupV1(deps.root,deps.door,deps.kernels,admitted,policy);releasePartitionPinV1(deps.root,admission.token,policy);if(!admission.committed){const unusable=partitionUnusableV1(deps.root,admitted,policy);return await rollBack("group-failed",unusable===undefined?"not-published":sealedNotRunOfGroupV1(unusable).kind+": "+sealedNotRunOfGroupV1(unusable).line);}}catch(error){const text=sealedErrorTextV1(error,languages);deps.say(text+"\n");return await rollBack("group-failed",oneLine(text));}
 }
 releasePin();record(doorDigest,"commit",verdict.reason);
 const status=staged.size>0?"promoted":statuses.get(deps.door)??"fresh";
 if(command!==undefined)say("verifiedCommitted",{digest:doorDigest.slice(0,12),command:label,seconds:Math.round(milliseconds/100)/10});else say("promoteDone",{digest:doorDigest.slice(0,12),status});
 return 0;
}
