import metadataDescriptorSchema from"../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json" with{type:"json"};
const metadataStageNonceUnits=Math.min("dependencies.json".length,metadataDescriptorSchema.definitions.RelativeBindingProtocol.const.maximumStageUnits)-1;
import{test,expect}from"bun:test";
import Ajv from"ajv";
import{readRepositoryDependencyBootstrapPreparationV1}from"../📋️contract/🟦️.ts";
import{dependencyStoreVerdictV1,withDependencyStoreWaitBoundV1,DEPENDENCY_STORE_WAIT_V1}from"../💰️funding/🟦️.ts";
import schema from"../🧬️schema.json";
import nativeSchema from"@semio-tech/process/artifacts/native-build/storage/schema.json";
import corpus from"./🔣️.json";
test("distinct preparation purpose admits no caller funding or broadened parent request",()=>{const ajv=new Ajv({strict:false}).addSchema(nativeSchema),admit=ajv.compile({...schema.definitions.PreparationRequest});for(const row of corpus.preparation){const value:any={version:1,purpose:"prepare-current-dependency-bootstrap",parent:{version:1,purpose:"mounted-parent-maintenance",wait:false,receiptSha256:"a".repeat(64),directory:{dev:1,ino:2,mode:16877},backing:{dev:1,ino:3,size:8588886016,allocatedBytes:8588886016},root:{dev:2,ino:4,mode:16877}}};if(row.change==="purpose")value.purpose="sync-preserving-current-dependency-producer";else if(row.change==="wait")value.parent.wait=true;else if(row.change!=="none")value[row.change]=38653657088;let accepted=true;try{readRepositoryDependencyBootstrapPreparationV1(value);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(admit(value));}});

import{readRepositoryDependencyAllocationMarkerV1}from"../📋️contract/🟦️.ts";
test("allocation marker remains closed primitive DATA and matches independent Ajv",()=>{const admit=new Ajv({strict:true}).compile(schema.definitions.AllocationMarker);for(const row of corpus.markers){const value:any={version:1,allocation:"1".repeat(32),owner:"repository:dependencies-store",bytes:8588886016};if(row.change==="owner")value.owner="foreign";else if(row.change==="bytes")value.bytes=1.5;else if(row.change!=="none")Object.defineProperty(value,row.change,{value:true,enumerable:true});let accepted=true;try{readRepositoryDependencyAllocationMarkerV1(JSON.stringify(value));}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(admit(value));}});

import{Database}from"bun:sqlite";
import ts from"typescript";
import{readFileSync}from"node:fs";
import{basename,relative}from"node:path";
import{repositoryCacheImagePublicationOptionsV1}from"../../🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{privateRepositoryWorkspaceV1}from"../../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";


test("current retained funding reaches the published envelope before the producer takes custody",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("setup.ts",source,ts.ScriptTarget.Latest,true);
 const node=tree.statements.find((step):step is ts.FunctionDeclaration=>ts.isFunctionDeclaration(step)&&step.name?.text==="setupRepositoryDependencyPublicationV1");
 expect(node).toBeDefined();
 const admit=new Ajv({strict:true}).compile(schema.definitions.RetainedPreparationFundingCase),db=new Database(":memory:");
 const compiled=ts.transpileModule(node!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 try{
  for(const row of corpus.retainedPreparationFunding){
   expect(admit(row),row.id).toBe(true);
   const invocation=Symbol("setup-invocation"),control=Symbol("setup-control"),events:string[]=[];
   let bytes=row.priorBytes,allocation="1".repeat(32);
   const owner="repository:dependencies-store",parent=Object.freeze({current:true});
   const ports={
    join:(...parts:string[])=>parts.join("/"),metadataSchema:{definitions:{Slot:{const:{directory:".publication"}}}},
    checkResourceLeaseControl:(phase:unknown)=>expect(phase).toBe(control),
    repositoryCacheImagePublicationOptionsV1:()=>({directory:"/image",filesystemBytes:36,maximumPhysicalBytes:40}),
    readNativeImageRetirementFileV1:()=>({bytes:Buffer.from('{"filesystemBytes":36,"maximumPhysicalBytes":40}')}),
    lstatSync:()=>{throw Object.assign(Error("No pending namespace"),{code:"ENOENT"});},
    observeRepositoryDependencyBootstrapFundingV1:async()=>({
     presence:"present",marker:{owner,allocation,bytes},
     state:{allocations:[{id:allocation,owner,kind:"artifact-publication",phase:"committed",bytes}]},
    }),
    observeRepositoryDependencyMaintenanceParentV1:async()=>{events.push("observe-parent");return{parent};},
    dependencyStoreShelteredByAncestorV1:()=>undefined,observeDependencyStoreHoldersV1:()=>({live:[],gone:[]}),
    readRepositoryDependencyFundingCurrentV1:()=>false,dependencyStoreVerdictV1,
    retryWhileDependencyFundingMovesV1:(_phase:unknown,body:()=>Promise<unknown>)=>body(),
    retryWhileDependencyStoreBusyV1:(_phase:unknown,body:()=>Promise<unknown>)=>body(),
    dependencyStoreWaitPortsForV1:()=>undefined,sayCachingV1:()=>{},
    refuseCachingV1:(_kind:string,key:string)=>Error(key==="storage.current-dependencies-reservation-did-not-reach-its"?"Current Dependencies reservation did not reach its published envelope":key),publishObservedNativePlatformImageV1:async()=>{events.push("publish");},
    withDependencyStoreWaitBoundV1:(_milliseconds:number,body:()=>Promise<unknown>)=>body(),DEPENDENCY_STORE_WAIT_V1:{verifiedMaintenanceMilliseconds:1},isRepoErrorV1:()=>false,
    prepareRepositoryDependencyBootstrapV1:async(original:unknown,phase:unknown,request:Record<string,unknown>)=>{
     expect(original).toBe(invocation);expect(phase).toBe(control);expect(request.parent).toBe(parent);
     expect(bytes).toBe(36);events.push("prepare");return{acquired:true};
    },
    retireObsoleteRepositoryDependencyGenerationsV1:async()=>{events.push("retire");},
    reconcileRepositoryDependencyBootstrapFundingV1:async()=>{
     events.push("reconcile");bytes=row.replacedBytes;allocation="2".repeat(32);
    },
   };
   const run=new Function(...Object.keys(ports),compiled+";return setupRepositoryDependencyPublicationV1;")(...Object.values(ports));
   let failure:unknown;
   try{await run(invocation,control);}catch(error){failure=error;}
   const decision=db.query("select ?1<36 as replaceFirst, max(?1,?2)=36 as mayPrepare").get(row.priorBytes,row.replacedBytes)as{replaceFirst:number;mayPrepare:number};
   const expected=[...(decision.replaceFirst?["reconcile"]:[]),...(decision.mayPrepare?["observe-parent","prepare","retire","reconcile"]:[])];
   expect(events,row.id).toEqual(expected);
   if(decision.mayPrepare)expect(failure,row.id).toBeUndefined();
   else expect(failure,row.id).toEqual(Error("Current Dependencies reservation did not reach its published envelope"));
  }
 }finally{db.close();}
});

test("the producer opens and syncs the fixed generation parent before immutable staging",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("producer.ts",source,ts.ScriptTarget.Latest,true);
 const node=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="prepareRepositoryDependencyGenerationParentV1");
 expect(node).toBeDefined();
 const admit=new Ajv({strict:true}).compile(schema.definitions.GenerationParentCase),db=new Database(":memory:");
 try{
  for(const row of corpus.generationParent){
   expect(admit(row),row.id).toBe(true);
   const events:string[]=[],identity={kind:"directory",dev:1n},check=()=>{};
   let entry=row.kind==="absent"?null:{kind:row.kind,dev:BigInt(row.device)};
   const sync=async()=>{events.push("child-sync");};
   const ports={
    dependencyInstallSchema:{$defs:{ProducerStageProtocol:{const:{rootRole:"j"}}}},
    withArtifactRelativeDirectoryV1:async(root:string,checkpoint:()=>void,body:Function)=>{
     expect(root).toBe("/partition");expect(checkpoint).toBe(check);
     return body({
      stat:()=>({dev:1n}),
      entry:async(name:string)=>{expect(name).toBe("j");return entry;},
      withNewDirectory:async(name:string,work:Function)=>{expect(name).toBe("j");expect(entry).toBeNull();events.push("create");entry=identity;return work({stat:()=>entry,sync});},
      withDirectoryPath:async(steps:unknown,work:Function)=>{expect(steps).toEqual([{name:"j",identity:entry}]);return work({stat:()=>entry,sync});},
      sync:async()=>{events.push("parent-sync");},
     });
    },
   };
   const run=new Function(...Object.keys(ports),ts.transpileModule(node!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return prepareRepositoryDependencyGenerationParentV1;")(...Object.values(ports));
   let failure:unknown;
   try{await run("/partition",check);}catch(error){failure=error;}
   const expected=db.query("select ?1 = 'absent' or (?1 = 'directory' and ?2 = 1) as accepted, ?1 = 'absent' as created").get(row.kind,row.device)as{accepted:number;created:number};
   expect(failure===undefined,row.id).toBe(row.accept);
   expect(failure===undefined,row.id).toBe(Boolean(expected.accepted));
   expect(events,row.id).toEqual(!expected.accepted?[]:expected.created?["create","child-sync","parent-sync"]:["child-sync","parent-sync"]);
  }
 }finally{db.close();}
});
test("bootstrap classifies every current generation from the physical ready cut",async()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("producer.ts",text,ts.ScriptTarget.Latest,true);
 const node=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="repositoryDependencyBootstrapResumeModeV1");
 expect(node).toBeDefined();
 const db=new Database(":memory:"),admit=new Ajv({strict:true}).compile(schema.definitions.ResumeModeCase);
 try{
  for(const row of corpus.resume){
   expect(admit(row),row.id).toBe(true);
   const directory={kind:"directory",dev:1n},entries=row.roots.map((exists,index)=>({exists,ready:row.ready[index]})),control=Object.freeze({sourcePort:true});
   const ports={basename,withArtifactRelativeDirectoryV1:async(_root:string,_check:Function,body:Function)=>body({
    stat:()=>directory,entry:async()=>row.container?directory:null,
    withDirectoryPath:async(_steps:unknown,body:Function)=>body({
     stat:()=>directory,entry:async(name:string)=>entries[Number(name)]!.exists?directory:null,
     withDirectoryPath:async([{name}]:[{name:string}],body:Function)=>body({entry:async()=>entries[Number(name)]!.ready?{kind:"file",nlink:1n,dev:1n}:null}),
    }),
   })};
   const run=new Function(...Object.keys(ports),ts.transpileModule(node!.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return repositoryDependencyBootstrapResumeModeV1;")(...Object.values(ports));
   const actual=await run("/root",{plans:entries.map((_,index)=>({scope:String(index),plan:{directory:"/root/j/"+index}}))},control,async(body:Function)=>body({check:(phase:unknown)=>expect(phase).toBe(control)}));
   const expected=db.query("select json_group_array(roots.key) filter (where roots.value=1 and ready.value=1) as retained, max(roots.value=1 and ready.value=0) as repair from json_each(?1) roots join json_each(?2) ready on ready.key=roots.key").get(JSON.stringify(row.roots),JSON.stringify(row.ready))as{retained:string;repair:number};
   expect([...actual.readyScopes].map(Number),row.id).toEqual(row.retained);
   expect(actual.needsRepair,row.id).toBe(row.repair);
   expect([...actual.readyScopes].map(Number),row.id).toEqual(JSON.parse(expected.retained));
   expect(actual.needsRepair,row.id).toBe(Boolean(expected.repair));
  }
 }finally{db.close();}
});

import{createHash}from"node:crypto";
import{readRepositoryDependencyMarkerPublicationIntentV1,repositoryDependencyMarkerPublicationIntentTextV1,repositoryDependencyFundingMarkerBytesV1}from"../💰️funding/📋️intent/🟦️.ts";
test("durable prepared marker event requires exact settled funding and canonical marker content",()=>{const db=new Database(":memory:");try{for(const row of corpus.intentCodec){const identity={dev:"1",ino:"2",mode:"16877",size:"0",nlink:"1",mtimeNs:"1",ctimeNs:"1"},contextSha256="a".repeat(64),allocation:any={id:"2".repeat(32),owner:"repository:dependencies-store",kind:"artifact-publication",phase:"committed",bytes:38653657088,funding:{version:1,phase:"settled",predecessor:{id:"1".repeat(32),owner:"repository:dependencies-store",kind:"artifact-publication",phase:"committed",bytes:8588886016},targetBytes:38653657088,contextSha256}},event:any={version:1,purpose:"publish-current-dependency-funding-marker",allocation,contextSha256,backingStamp:"actual-backing",expectedSequence:12,prepared:{version:1,platform:"posix",windows:null,parent:identity,names:["dependencies.json"],name:"dependencies.json",stage:{name:"."+"b".repeat(metadataStageNonceUnits),identity:{...identity,ino:"3",mode:"33188",size:String(repositoryDependencyFundingMarkerBytesV1(allocation).length)},sha256:createHash("sha256").update(repositoryDependencyFundingMarkerBytesV1(allocation)).digest("hex")},prior:{identity:{...identity,ino:"4",mode:"33188"},sha256:contextSha256},retainedName:"."+"b".repeat(metadataStageNonceUnits),authority:false}};if(row.change==="phase")allocation.funding.phase="reserved";if(row.change==="bytes")allocation.bytes=1;if(row.change==="owner")allocation.owner="foreign";if(row.change==="context")event.prepared.prior.sha256="f".repeat(64);if(row.change==="sha256")event.prepared.stage.sha256="f".repeat(64);if(row.change==="authority")event.prepared.authority=true;let accepted=true,failure:string|undefined;try{const text=repositoryDependencyMarkerPublicationIntentTextV1(event),decoded=readRepositoryDependencyMarkerPublicationIntentV1(text);expect(decoded.prepared.parent.dev).toBe("1");expect(Object.isFrozen(decoded.prepared.stage.identity)).toBe(true);}catch(error){failure=String(error);accepted=false;}expect(accepted,row.id+":"+(failure??"")).toBe(row.accept);expect(accepted,row.id).toBe(Boolean((db.query("select ?='none' accepted").get(row.change)as{accepted:number}).accepted));}}finally{db.close();}});

import{requireRepositoryDependencyMarkerPublicationBindingV1}from"../💰️funding/📋️intent/🟦️.ts";
test("actual funding owner recovers every durable marker cut before current-marker return",async()=>{const text=readFileSync(new URL("../💰️funding/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("funding.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="reconcileRepositoryDependencyBootstrapFundingV1");expect(node).toBeDefined();const db=new Database(":memory:");try{for(const row of corpus.markerPublication){const events:string[]=[],invocation=Symbol("source-boundary-invocation"),control=Symbol("source-boundary-control"),old={id:"1".repeat(32),owner:"repository:dependencies-store",kind:"artifact-publication",phase:"committed",bytes:8588886016},oldBytes=repositoryDependencyFundingMarkerBytesV1(old as never),contextSha256=createHash("sha256").update(oldBytes).digest("hex"),allocation:any={id:"2".repeat(32),owner:old.owner,kind:old.kind,phase:old.phase,bytes:38653657088,funding:{version:1,phase:"settled",predecessor:old,targetBytes:38653657088,contextSha256}},bytes=repositoryDependencyFundingMarkerBytesV1(allocation),sha256=createHash("sha256").update(bytes).digest("hex"),identity={dev:1n,ino:2n,mode:16877n,size:0n,nlink:1n,mtimeNs:1n,ctimeNs:1n},retained={...identity,ino:4n,mode:33188n,size:BigInt(oldBytes.length)},dataIdentity=(value:typeof identity)=>Object.fromEntries(Object.entries(value).map(([key,value])=>[key,value.toString()])),prepared:any={version:1,platform:row.retained==="reserved-name"?"windows":"posix",windows:row.retained==="reserved-name"?{parent:{volumeSerial:"1",fileId:"1".repeat(32),attributes:16,security:"a".repeat(64),streams:"b".repeat(64)},stage:{volumeSerial:"1",fileId:"2".repeat(32),attributes:0,security:"a".repeat(64),streams:"b".repeat(64)},prior:{volumeSerial:"1",fileId:"3".repeat(32),attributes:0,security:"a".repeat(64),streams:"b".repeat(64)}}:null,parent:dataIdentity({...identity,ino:row.phase==="foreign-root"?20n:2n}),names:["dependencies.json"],name:"dependencies.json",stage:{name:"."+"b".repeat(metadataStageNonceUnits),identity:dataIdentity({...identity,ino:3n,mode:33188n,size:BigInt(bytes.length)}),sha256},prior:{identity:dataIdentity(retained),sha256:contextSha256},retainedName:"."+"c".repeat(metadataStageNonceUnits),authority:false},intent:any={version:1,purpose:"publish-current-dependency-funding-marker",allocation,contextSha256,backingStamp:row.phase==="foreign-backing"?"foreign":"actual",expectedSequence:12,prepared},pending=row.phase==="no-intent"?undefined:{intent,baseline:{contextSha256,allocation},text:"source prepared event",stamp:"source-stamp"},marker=row.target==="absent"?undefined:{version:1,allocation:row.target==="current"?allocation.id:old.id,owner:old.owner,bytes:row.target==="current"?allocation.bytes:old.bytes},observation={presence:"present",state:{sequence:12,allocations:[allocation]},marker,markerSha256:row.target==="current"?sha256:contextSha256,markerIntent:!!pending},claim=Object.freeze({sourceClaim:true}),recovery=Object.freeze({sourceRecovery:true}),issuer={metadataInfo:()=>({sha256:"a".repeat(64)}),recover:async()=>{events.push("actual-funding-recover");return claim;},read:(actual:unknown)=>{expect(actual).toBe(claim);return{phase:"settled",root:"/partition/m",allocation,backingStamp:"actual",expectedSequence:12};},settle:async()=>{throw Error("Already settled funding must not settle twice");}},directory={stat:()=>identity,captureFileRecovery:async(actual:unknown)=>{events.push("generic-fresh-capture");expect(actual).toBe(prepared);if(row.phase==="copied-stage")throw Error("Actual physical stage identity differs");return recovery;},recoverFile:async(actual:unknown)=>{expect(actual).toBe(recovery);events.push("generic-recover");return{sha256,retained:{name:"."+"c".repeat(metadataStageNonceUnits),identity:retained,sha256:contextSha256}};},entry:async()=>({kind:"file",...retained}),remove:async()=>{events.push("exact-retained-remove");},sync:async()=>{},names:async()=>["."+"d".repeat(metadataStageNonceUnits)]},ports={defineNativeFundingMetadataRoleV1:()=>Object.freeze({sourceRole:true}),owner:old.owner,checkResourceLeaseControl:(actual:unknown)=>expect(actual).toBe(control),withFundingParentV1:async(actual:unknown,phase:unknown,body:Function)=>{expect(actual).toBe(invocation);expect(phase).toBe(control);return body({},control,{root:"/partition/m",maximumArtifactBytes:allocation.bytes});},observeFundingV1:async()=>observation,withNativePlatformProtectedFundingReplacementV1:async(_parent:unknown,_phase:unknown,_origin:unknown,_policy:unknown,body:Function)=>body(issuer),readRepositoryDependencyMarkerIntentFileV1:()=>pending,repositoryDependencyFundingMarkerBytesV1,createHash,withNativePlatformProtectedMaintenanceReadV1:async(_parent:unknown,_phase:unknown,body:Function)=>body({root:"/partition/m",check:()=>{}},control),withArtifactRelativeDirectoryV1:async(_root:string,_check:Function,body:Function)=>body(directory),requireRepositoryDependencyMarkerPublicationBindingV1,artifactRelativeFilePublicationStageNameV1:()=>true,readNativeImageRetirementFileV1:()=>({bytes}),join:(...parts:string[])=>parts.join("/"),removeRepositoryDependencyMarkerIntentFileV1:async(_root:string,actual:unknown)=>{expect(actual).toBe(pending);events.push("intent-remove");}},run=new Function(...Object.keys(ports),ts.transpileModule(node!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return reconcileRepositoryDependencyBootstrapFundingV1;")(...Object.values(ports));let accepted=true;try{await run(invocation,control);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(Boolean((db.query("select ?='prepared' accepted").get(row.phase)as{accepted:number}).accepted));if(row.accept){expect(events,row.id).toEqual(["actual-funding-recover","generic-fresh-capture","generic-recover","exact-retained-remove","intent-remove"]);}else expect(events.includes("intent-remove"),row.id).toBe(false);}}finally{db.close();}});

test("ordinary receiver refuses present or unreadable funding metadata while only absent journal is settled",()=>{const source=readFileSync(new URL("../../../📋️readiness/💰️funding/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("funding-reader.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireRepositoryDependencyFundingSettledV1");expect(node).toBeDefined();const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.definitions.FundingReadinessCase);try{for(const row of corpus.fundingReadiness){expect(validate(row)).toBe(true);let checks=0;const ports={fundingProtocol:schema.definitions.MarkerPublicationProtocol.const,join:(...parts:string[])=>parts.join("/"),lstatSync:()=>{if(row.presence!=="present")throw Object.assign(Error("actual source-port metadata observation"),{code:row.presence==="absent"?"ENOENT":"EACCES"});return{};}},run=new Function(...Object.keys(ports),ts.transpileModule(node!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return requireRepositoryDependencyFundingSettledV1;")(...Object.values(ports));let accepted=true;try{run("/image",()=>{checks++;});}catch{accepted=false;}expect(accepted).toBe(row.accept);expect(accepted).toBe(Boolean((db.query("select ?='absent' accepted").get(row.presence)as{accepted:number}).accepted));expect(checks).toBeGreaterThan(1);}}finally{db.close();}});

import{readRepositoryDependencyMarkerJournalV1}from"../💰️funding/📋️intent/📜️journal/🟦️.ts";
test("funding marker journal reserves exact descriptor names before a prepared publication event",()=>{const db=new Database(":memory:"),rowSchema=new Ajv({strict:true}).compile(schema.definitions.MarkerJournalCase);try{for(const row of corpus.markerJournal){expect(rowSchema(row)).toBe(true);const contextSha256="a".repeat(64),allocation:any={id:"2".repeat(32),owner:"repository:dependencies-store",kind:"artifact-publication",phase:"committed",bytes:38653657088,funding:{version:1,phase:"settled",predecessor:{id:"1".repeat(32),owner:"repository:dependencies-store",kind:"artifact-publication",phase:"committed",bytes:8588886016},targetBytes:38653657088,contextSha256}},parent={dev:"1",ino:"2",mode:"16877",size:"0",nlink:"1",mtimeNs:"1",ctimeNs:"1"},prior={identity:{...parent,ino:"4",mode:"33152",size:"100"},sha256:contextSha256},baseline:any={version:1,purpose:"plan-funded-system-metadata",roleSha256:"d".repeat(64),allocation,contextSha256,backingStamp:"actual-backing",expectedSequence:12,parent,prior,names:["dependencies.json"],plan:{name:"dependencies.json",stageName:"."+"b".repeat(metadataStageNonceUnits),retainedName:"."+"b".repeat(metadataStageNonceUnits),windows:null}},prepared:any={version:1,platform:"posix",windows:null,parent,names:baseline.names,name:baseline.plan.name,stage:{name:baseline.plan.stageName,identity:{...parent,ino:"3",mode:"33152",size:String(repositoryDependencyFundingMarkerBytesV1(allocation).length)},sha256:createHash("sha256").update(repositoryDependencyFundingMarkerBytesV1(allocation)).digest("hex")},prior,retainedName:baseline.plan.retainedName,authority:false},event:any={version:1,purpose:"publish-current-dependency-funding-marker",allocation,contextSha256,backingStamp:baseline.backingStamp,expectedSequence:12,prepared};if(row.change==="foreign-plan")prepared.stage.name="."+"c".repeat(metadataStageNonceUnits);if(row.change==="foreign-allocation")event.allocation={...allocation,id:"3".repeat(32)};if(row.change==="foreign-prior")prepared.prior={...prior,identity:{...prior.identity,ino:"5"}};let text=JSON.stringify(baseline)+"\n";if(!["baseline","unprepared-stage"].includes(row.change))text+=JSON.stringify(event)+"\n";if(row.change==="extra-record")text+="{}\n";if(row.change==="partial-record")text=text.slice(0,-1);let accepted=true,failure:string|undefined;try{const value=readRepositoryDependencyMarkerJournalV1(text);expect(value.baseline.plan.stageName).toBe(baseline.plan.stageName);expect(!!value.intent).toBe(row.change==="prepared");}catch(error){failure=String(error);accepted=false;}expect(accepted,row.id+":"+(failure??"")).toBe(row.accept);const oracle=db.query("select ? in ('baseline','prepared','unprepared-stage') accepted").get(row.change)as{accepted:number};expect(accepted,row.id).toBe(Boolean(oracle.accepted));}}finally{db.close();}});

test("actual setup frontdoor returns a proved current empty image to the existing initializer without effects",async()=>{const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("setup.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="setupRepositoryDependencyPublicationV1");expect(node).toBeDefined();const db=new Database(":memory:"),admit=new Ajv({strict:true}).compile(schema.definitions.InitializationDispatchCase);try{for(const row of corpus.initializationDispatch){expect(admit(row)).toBe(true);const invocation=Symbol("unit-source-invocation"),control=Symbol("unit-source-control"),events:string[]=[],effect=()=>{events.push("unexpected-effect");throw Error("Empty initial branch must not publish prepare retire or replace funding");},ports={join:(...parts:string[])=>parts.join("/"),metadataSchema:{definitions:{Slot:{const:{directory:".publication"}}}},checkResourceLeaseControl:(actual:unknown)=>expect(actual).toBe(control),repositoryCacheImagePublicationOptionsV1:(original:unknown,phase:unknown)=>{expect(original).toBe(invocation);expect(phase).toBe(control);return{directory:"/image",filesystemBytes:36,maximumPhysicalBytes:40};},readNativeImageRetirementFileV1:()=>({bytes:Buffer.from(JSON.stringify({filesystemBytes:row.current?36:8,maximumPhysicalBytes:40}))}),lstatSync:()=>{if(!row.pending)throw Object.assign(Error("No pending namespace"),{code:"ENOENT"});return{};},observeRepositoryDependencyBootstrapFundingV1:async(original:unknown,phase:unknown)=>{expect(original).toBe(invocation);expect(phase).toBe(control);events.push("actual-empty-observation");return{presence:"initial-empty",authority:false};},observeRepositoryDependencyMaintenanceParentV1:effect,dependencyStoreShelteredByAncestorV1:()=>undefined,observeDependencyStoreHoldersV1:()=>({live:[],gone:[]}),readRepositoryDependencyFundingCurrentV1:()=>false,dependencyStoreVerdictV1,withDependencyStoreWaitBoundV1:(_milliseconds:number,body:()=>Promise<void>)=>body(),DEPENDENCY_STORE_WAIT_V1,isRepoErrorV1:()=>false,sayCachingV1:effect,prepareRepositoryDependencyBootstrapV1:effect,retireObsoleteRepositoryDependencyGenerationsV1:effect,publishObservedNativePlatformImageV1:effect,reconcileRepositoryDependencyBootstrapFundingV1:effect},run=new Function(...Object.keys(ports),ts.transpileModule(node!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return setupRepositoryDependencyPublicationV1;")(...Object.values(ports));let accepted=true;try{await run(invocation,control);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(events,row.id).toEqual(["actual-empty-observation"]);expect(accepted,row.id).toBe(Boolean((db.query("select ?1=1 and ?2=0 accepted").get(Number(row.current),Number(row.pending))as{accepted:number}).accepted));}}finally{db.close();}});

test("asset publication accepts the exact role-scoped readiness Original",()=>{
 const file=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("publication.ts",file,ts.ScriptTarget.Latest,true);
 const declaration=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="repositoryCacheImagePublicationOptionsV1");
 expect(declaration).toBeDefined();
 using oracle=new Database(":memory:");
 const admitted=oracle.query<{ok:number},[string]>("select json_extract(?1,'$[0]')='tools' and json_extract(?1,'$[1]')='setup' and json_extract(?1,'$[2]')='all' and (json_array_length(?1)=3 or (json_array_length(?1)=4 and json_extract(?1,'$[3]') in ('worker','server'))) as ok");
 for(const row of corpus.setupAllPublication){
  expect(Boolean(admitted.get(JSON.stringify(row.args[0]==="repo"?row.args.slice(1):row.args))?.ok)).toBe(row.accepted);
  const issued=Symbol("Original"),control=Symbol("control"),partition={directory:"/dependencies",filesystemBytes:32,capacityBytes:64,maximumLogicalBytes:64};
  let budgetReads=0;
  const ports={
   requireIssuedResourceControlInvocationV1:(phase:unknown,invocation:unknown)=>{expect(phase).toBe(control);if(invocation!==issued)throw Error("Unissued");},
   checkResourceLeaseControl:(phase:unknown)=>expect(phase).toBe(control),
   readIssuedScriptProcessEnvelopeV1:()=>({capabilities:issued}),
   readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{arguments:row.args},repositoryRoot:"/repo",originalRoot:"/repo"}),
   requireRepositoryCachePartitionV1:(budget:{partitions:Record<string,unknown>},id:string)=>budget.partitions[id],resolve:(...parts:string[])=>parts.join("/"),nativeImageRootV1:(path:string)=>path,
   repositoryCacheBudgetV1:()=>{budgetReads++;return {partitions:{dependencies:partition,leases:{directory:"/leases"}}};},
   isToolsSetupAllV1,
  };
  const compiled=ts.transpileModule(declaration!.getText(tree).replace(/^export\s+/u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const run=new Function(...Object.keys(ports),compiled+";return repositoryCacheImagePublicationOptionsV1;")(...Object.values(ports));
  if(row.accepted)expect(run(issued,control,"dependencies").directory,row.id).toBe(partition.directory);
  else expect(()=>run(issued,control,"dependencies"),row.id).toThrow(/setup-all/);
  expect(()=>run(Symbol("foreign"),control,"dependencies")).toThrow("Unissued");
  expect(budgetReads,row.id).toBe(Number(row.accepted));
 }
});

import{isToolsSetupAllV1}from"../../../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";

test("issued worker bootstrap reaches its Dependencies publication options",async()=>{
 const repository=await privateRepositoryWorkspaceV1();
 for(const row of corpus.setupAllPublication.filter(row=>row.id==="readiness-worker"||row.id==="foreign-role")){
  const result=repository.invoke(async original=>{
   const control=createIssuedResourceControlV1(original,"test:setup-role",0);
   const options=repositoryCacheImagePublicationOptionsV1(original,control,"dependencies");
   expect(options.control).toBe(control);
   expect(relative(repository.root,options.directory).startsWith("..")).toBe(false);
  },{arguments:row.args,maximumElapsedMilliseconds:30000});
  if(row.accepted)await result;
  else await expect(result).rejects.toThrow("setup-all");
 }
},30000);
