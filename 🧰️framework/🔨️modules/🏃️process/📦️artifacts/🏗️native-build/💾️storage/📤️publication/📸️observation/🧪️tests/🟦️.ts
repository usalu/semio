import{test,expect}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import ts from"typescript";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import schema from"./🧬️schema.json";
import corpus from"./🔣️.json";
const source=()=>readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
function capture(ports:Record<string,unknown>,name="captureObservedNativeImagePublicationV1"){
 const tree=ts.createSourceFile("observation.ts",source(),ts.ScriptTarget.Latest,true);
 const names=new Set([name,"readObservedNativeImagePublicationV1","directoryPublicationRemapV1","requireObservedNativeMountV1","requireNativeImageMountAssociationV1"]);
 const functions=tree.statements.filter((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&!!node.name&&names.has(node.name.text));
 const body=functions.map(fn=>fn.getText(tree).replace(/^export\s+/u,"")).join("\n");
 return new Function(...Object.keys(ports),ts.transpileModule(body,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return "+name+";")(...Object.values(ports));
}
test("observed publication neutral unchanged backing and quota laws match Ajv and SQLite",()=>{expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);const db=new Database(":memory:");try{for(const row of corpus){let checks=0;const directory={isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino:2n},backing={isFile:()=>true,isSymbolicLink:()=>false,nlink:1n,dev:1n,ino:3n,size:BigInt(row.backing)},root={...directory,dev:4n,ino:5n},record={bytes:Buffer.from(JSON.stringify({version:1,dev:1,ino:row.identity?3:30,size:row.backing,filesystemBytes:row.authored,maximumPhysicalBytes:row.physical}))},ports={exports:{},join,process:{platform:"darwin"},lstatSync:(p:string)=>p.endsWith("fixed.dir")?backing:p.endsWith("/m")?root:directory,nativeStorageBackendOfDirectoryV1:()=>({backingFilename:"fixed.dir"}),nativeStorageMountedAtV1:()=>true,nativeImageRootV1:()=>"/image/m",nativeImageAttachedV1:()=>true,nativeImageBackingAllocatedBytesV1:()=>BigInt(row.allocated),readNativeImageRetirementFileV1:()=>record,nativeStoragePublicationReceiptViolationsV1:()=>[],nativeStoragePublicationV1:()=>({fundingEnvelopeBytes:()=>undefined}),createHash:()=>({update:()=>({digest:()=>"a".repeat(64)})}),readNativeImagePublicationRequestV1:(x:unknown)=>x};let accepted=false;try{const result=capture(ports)({directory:"/image",filesystemBytes:row.requested,maximumPhysicalBytes:row.physical},()=>{checks++;if(!row.custody)throw Error("Custody lost");});accepted=true;expect(result.backing.size).toBe(row.backing);expect(result.purpose).toBe("current-exact-publication");expect(result.initialState).toBe("mounted");}catch{}const oracle=db.query("select ? and ? and ?<=? and ?<=? accepted").get(row.identity,row.custody,row.backing,row.physical,row.allocated,row.physical)as{accepted:number};expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(Boolean(oracle.accepted));expect(checks).toBeGreaterThan(0);}}finally{db.close();}});

import ordering from"./ordering.json";
import orderingSchema from"./ordering.schema.json";
const library=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
function extract(path:string,name:string){const text=readFileSync(path,"utf8"),tree=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true),fn=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text===name);if(!fn)throw Error("Actual production function required: "+name);return fn.getText(tree).replace(/^export\s+/u,"");}
test("genuine setup-all publication completes before ordinary receiver and refuses without reader",async()=>{expect(new Ajv({strict:true}).validate(orderingSchema,ordering)).toBe(true);const path=join(library,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🟦️.ts"),db=new Database(":memory:");try{for(const row of ordering){let reconciled=false;const events:string[]=[],invocation=Object.freeze({original:true}),control=Object.freeze({phase:true}),ports={join,metadataSchema:{definitions:{Slot:{const:{directory:".publication"}}}},checkResourceLeaseControl:(actual:unknown)=>expect(actual).toBe(control),repositoryCacheImagePublicationOptionsV1:(actual:unknown,phase:unknown,id:string)=>{events.push("authenticate");expect(actual).toBe(invocation);expect(phase).toBe(control);expect(id).toBe("dependencies");if(row.id==="foreign-purpose")throw Error("Purpose refusal");return{directory:"/dependencies",filesystemBytes:36,maximumPhysicalBytes:40,control};},lstatSync:()=>{events.push("pending");if(row.pending==="unreadable")throw Object.assign(Error("Unreadable pending namespace"),{code:"EACCES"});if(row.pending==="absent")throw Object.assign(Error("No pending namespace"),{code:"ENOENT"});return{};},readNativeImageRetirementFileV1:()=>{events.push("read");if(row.receipt==="absent"||row.receipt==="unreadable")throw Object.assign(Error("Metadata refusal"),{code:row.receipt==="absent"?"ENOENT":"EACCES"});return{bytes:Buffer.from(JSON.stringify({filesystemBytes:row.receipt==="current"?36:8,maximumPhysicalBytes:40}))};},observeRepositoryDependencyBootstrapFundingV1:async(actual:unknown,phase:unknown)=>{events.push("funding-observe");expect(actual).toBe(invocation);expect(phase).toBe(control);const old={id:"old",owner:"repository:dependencies-store",bytes:8,kind:"artifact-publication",phase:"committed"},current={...old,id:"current",bytes:36},funding={phase:row.funding==="reserved"?"reserved":"settled",predecessor:old,targetBytes:36},transition={...current,phase:row.funding==="reserved"?"reserved":"committed",funding};return{presence:"present",state:{allocations:reconciled||row.funding==="current"?[current]:row.funding==="reserved"?[old,transition]:row.funding==="settled-marker-old"?[transition]:[old]},marker:{allocation:reconciled||row.funding==="current"?"current":"old",owner:old.owner,bytes:reconciled||row.funding==="current"?36:8}};},observeRepositoryDependencyMaintenanceParentV1:async()=>{events.push("parent");return{parent:{observed:true}};},prepareRepositoryDependencyBootstrapV1:async()=>{events.push("prepare");return{acquired:true};},dependencyStoreShelteredByAncestorV1:()=>undefined,observeDependencyStoreHoldersV1:()=>({live:[],gone:[]}),readRepositoryDependencyFundingCurrentV1:()=>false,dependencyStoreVerdictV1:()=>"unverified",sayCachingV1:()=>{},retryWhileDependencyStoreBusyV1:async(_actual:unknown,attempt:()=>Promise<{value:unknown}>)=>(await attempt()).value,retryWhileDependencyFundingMovesV1:async(_actual:unknown,attempt:()=>Promise<unknown>)=>attempt(),dependencyStoreWaitPortsForV1:()=>({}),retireObsoleteRepositoryDependencyGenerationsV1:async()=>{events.push("retire");return[];},reconcileRepositoryDependencyBootstrapFundingV1:async()=>{events.push("reconcile");reconciled=!("reconcile"in row&&row.reconcile==="still-old");},publishObservedNativePlatformImageV1:async(options:{control:unknown})=>{events.push("publish");expect(options.control).toBe(control);if(row.publish==="refuse")throw Error("Busy physical writer");}},run=new Function(...Object.keys(ports),ts.transpileModule(extract(path,"setupRepositoryDependencyPublicationV1"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return setupRepositoryDependencyPublicationV1;")(...Object.values(ports));try{await run(invocation,control);events.push("reader");}catch{}expect(events,row.id).toEqual(row.events);const oracle=db.query("select (?='ok' and ? not in ('unreadable') and ?!='foreign-purpose' and ?!='unreadable' and ?!='still-old') admitted").get(row.publish,row.receipt,row.id,row.pending,row.reconcile??"settles")as{admitted:number};expect(events.includes("reader"),row.id).toBe(Boolean(oracle.admitted));}
const runtime=readFileSync(join(library,"🏗️build/⌨️command/⚙️runtime/🟦️.ts"),"utf8");
const preparing=runtime.indexOf('const preparing=command==="tools"&&resolved.args[1]==="setup"&&resolved.args[2]==="all"');
const dispatch=runtime.indexOf(".setupDependencyStoreSealedV1(invocation,phaseControl,root)");
const reader=runtime.indexOf('profileMarkV1("dependencies.opening")');
expect(preparing).toBeGreaterThan(0);
expect(dispatch).toBeGreaterThan(preparing);
expect(reader).toBeGreaterThan(dispatch);
expect(runtime.slice(preparing,dispatch)).toContain("if(preparing)");
expect(runtime.slice(preparing,dispatch)).toContain(".parseToolsSetupAllV1(resolved.args)");
const sealed=extract(join(library,"🏗️build/🧰️tool-setup/🧷️store-stamp/🟦️.ts"),"setupDependencyStoreSealedV1");
expect(sealed).toContain("setupRepositoryDependencyPublicationV1(invocation,control,revalidate)");
expect(sealed.indexOf("await actual.fund(")).toBeGreaterThan(sealed.indexOf("if(sealed.current)"));
const ownerPath=new URL("../../🎛️owner/🟦️.ts",import.meta.url),owner=readFileSync(ownerPath,"utf8"),body=extract(decodeURI(ownerPath.pathname),"publishNativeImagePublicationV1");expect(body.indexOf("captureObservedNativeImagePublicationV1")).toBeGreaterThan(body.indexOf("captureResourceLeaseWriterProofV1"));expect(body.indexOf("acceptNativeImagePublicationV1(options,request")).toBeGreaterThan(body.indexOf("captureObservedNativeImagePublicationV1"));expect(owner).toContain('Symbol("canonical-observed-publication")');
}finally{db.close();}});

import{EventEmitter}from"node:events";
import publicationSchema from"../../🧬️schema/🔣️.json";
test("actual fixed publication body and cleanup carry captured Source through immutable stdin on both directory hosts",async()=>{const owner=decodeURI(new URL("../../🎛️owner/🟦️.ts",import.meta.url).pathname),db=new Database(":memory:");try{for(const platform of["linux","win32"]){const events:string[]=[],body=Object.freeze({body:true}),childControl=Object.freeze({child:true}),enrollment=Object.freeze({enrollment:true}),entry=Object.freeze({entry:true}),retained=Object.freeze({retained:true}),source=Object.freeze({input:"immutable Source "+platform}),token=Object.freeze({token:true}),controller=new AbortController(),scope:any={body,enrollment,options:{directory:"/image",control:body},request:{purpose:"current-exact-publication",initialState:"inactive"},resource:"native-fixed-image:/image",childMilliseconds:1000,maximumOutputBytes:4096,maximumOutputLines:32,dispatches:0,bodyCommands:0,cleanupCommands:0,pending:false,mapping:"inactive"},ports:Record<string,unknown>={process:{platform},schema:publicationSchema,join,nativeStorageMountedAtV1:()=>false,nativeStorageDispatchKeyAtV1:()=>platform,nativeImageRootV1:()=>"/image/m",nativeStoragePublicationV1:()=>({runtimeEntry:()=>({declaration:true}),commandAdmitted:()=>false,withCommandAdmission:(request:{signal:AbortSignal},run:Function)=>run(request.signal)}),captureRuntimeEntryV1:async(_declaration:unknown,actual:unknown)=>{expect(actual).toBe(body);events.push("capture");return entry;},retainRuntimeEntryCleanupV1:(actual:unknown,funding:unknown,phase:unknown)=>{expect(actual).toBe(entry);expect(funding).toBe(enrollment);expect(phase).toBe(body);events.push("retain");return retained;},capturedRuntimeEntryCommandV1:(actual:unknown,phase:unknown)=>{expect(actual).toBe(entry);expect(phase).toBe(childControl);return source;},capturedRuntimeEntryCleanupCommandV1:(actual:unknown,funding:unknown)=>{expect(actual).toBe(retained);expect(funding).toBe(enrollment);events.push("cleanup-source");return source;},requireNativeImagePublicationV1:(actual:unknown)=>{expect(actual).toBe(token);return scope;},checkBacking:()=>scope,checkResourceLeaseControl:()=>{},withRequestedIssuedResourceControlV1:async(actual:unknown,_maximum:number,run:Function)=>{expect(actual).toBe(body);return run(childControl);},nativeImageAttachCommandV1:()=>false,nativeFixedPublicationCommandV1:(_options:unknown,_action:unknown,_state:unknown,actual:unknown)=>{expect(actual).toBe(source);return{program:"/owned",args:[],cwd:"/image",env:{},input:source.input};},captureOwnedCommandV1:async(_program:unknown,_args:unknown,_cwd:unknown,options:{control:unknown;input:unknown})=>{expect(options.control).toBe(childControl);expect(options.input).toEqual({version:1,base64:Buffer.from(source.input).toString("base64")});events.push("body-stdin");return"";},observePublication:async()=>{scope.mapping="inactive";},withAcceptedPhysicalCleanupOperationV1:async(actual:unknown,run:Function)=>{expect(actual).toBe(enrollment);return run();},requireArtifactDescriptorClosureV1:()=>{},readAcceptedPhysicalCleanupV1:()=>({cleanupSignal:controller.signal}),checkAcceptedPhysicalCleanupV1:()=>1000,terminateOwnedChildTree:()=>{throw Error("No child termination expected");},spawn:(_program:unknown,_args:unknown,options:{stdio:unknown})=>{expect(options.stdio).toEqual(["pipe","pipe","pipe"]);const child:any=new EventEmitter();child.stdin=Object.freeze({stdin:true});child.stdout=new EventEmitter();child.stderr=new EventEmitter();queueMicrotask(()=>{child.stdout.emit("end");child.stderr.emit("end");events.push("child-close");child.emit("close",0,null);});events.push("spawn");return child;},publishOwnedAuxiliaryInputV1:async(_stdin:unknown,input:string)=>{expect(input).toBe(source.input);events.push("cleanup-stdin");}};const compile=(names:string[],result:string)=>new Function(...Object.keys(ports),ts.transpileModule(names.map(name=>extract(owner,name)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return "+result+";")(...Object.values(ports));await compile(["admitPublicationBodyDispatch","capturePublicationBodyCommand"],"capturePublicationBodyCommand")(token,"information");expect(scope.runtimeEntry).toBe(entry);expect(scope.runtimeCleanup).toBe(retained);await compile(["capturePublicationCleanupCommand"],"capturePublicationCleanupCommand")(token,"information");events.push("settled");expect(scope.pending).toBe(false);const order=db.query("select ?<? and ?<? and ?<? ordered").get(events.indexOf("capture"),events.indexOf("body-stdin"),events.indexOf("retain"),events.indexOf("cleanup-source"),events.indexOf("cleanup-stdin"),events.indexOf("settled"))as{ordered:number};expect(order.ordered).toBe(1);expect(events.filter(x=>x==="capture")).toHaveLength(1);}}finally{db.close();}});

import groupCases from"./group.json";
import storageSchema from"../../../🧬️schema/🔣️.json";
import{readNativeProtectedArtifactExistingInputGroupV1}from"../../../🌐️platform/📋️contract/🟦️.ts";
test("observed current input manifest DATA cannot claim fresh staging or readiness",()=>{const ajv=new Ajv({strict:false}),admit=ajv.compile({...storageSchema.definitions.ProtectedArtifactExistingInputGroup,definitions:storageSchema.definitions}),db=new Database(":memory:");try{for(const row of groupCases){const value:any={version:1,purpose:row.purpose,group:{version:1,purpose:"stage-immutable-artifact-input-group",batches:[{version:1,purpose:"stage-fresh-immutable-artifact-inputs",roots:["j/current"],files:[{root:0,path:"package.json",bytes:2,sha256:"a".repeat(64),data:"e30="}]}]}};if(row.extra)value.fresh=true;let accepted=true;try{readNativeProtectedArtifactExistingInputGroupV1(value);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(admit(value));expect(accepted,row.id).toBe(Boolean((db.query("select ?='observe-current-artifact-input-group' and ?=0 accepted").get(row.purpose,Number(row.extra))as{accepted:number}).accepted));}}finally{db.close();}});

import groupFreshness from"./group-freshness.json";
import selectiveStage from"./selective-stage.json";
import{readNativeProtectedArtifactInputStageV1}from"../../../🌐️platform/📋️contract/🟦️.ts";
import{createHash as inputHash}from"node:crypto";

import {protectedArtifactPhysicalReadCheckpointV1} from "../../🌐️platform/🧮️read-plan/🟦️.ts";

function fixtureReadWriter(){
 const options={directory:"/owner/image",leaseDirectory:"/owner/leases"};
 const proof=Object.freeze({writer:true}),enrollmentControl=Object.freeze({enrollment:true});
 const binding={directory:options.leaseDirectory,resource:"native-fixed-image:"+options.directory,path:options.leaseDirectory+"/writer"};
 return {scope:{options,proof,enrollmentControl},ports:{
  protectedArtifactPhysicalReadCheckpointV1,
  resourceLeasePathV1:(directory:string,resource:string)=>{
   expect(directory).toBe(binding.directory);expect(resource).toBe(binding.resource);return binding.path;
  },
  requireResourceLeaseWriterProofV1:(actual:unknown,resource:unknown,control:unknown)=>{
   expect(actual).toBe(proof);expect(resource).toEqual(binding);expect(control).toBe(enrollmentControl);
  },
 }};
}

test("the native stage verifies previously ready roots before creating any absent siblings",async()=>{
 const path=decodeURI(new URL("../../🌐️platform/🟦️.ts",import.meta.url).pathname);
 const names=["recordProtectedArtifactExistingInputGroupV1","stageNativePlatformProtectedArtifactInputGroupV1","requireProtectedArtifactInputGroupOwnerV1","readProtectedArtifactInputGroupOwnedV1","withProtectedArtifactReadRootV1"];
 const code=ts.transpileModule(names.map(name=>extract(path,name)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return {stage:stageNativePlatformProtectedArtifactInputGroupV1,read:readProtectedArtifactInputGroupOwnedV1};";
 const db=new Database(":memory:"),admit=new Ajv({strict:false}).compile({...storageSchema.definitions.ProtectedArtifactSelectiveInputGroup,definitions:storageSchema.definitions});
 const sha=(value:string)=>inputHash("sha256").update(value).digest("hex");
 const bytes="{}";
 const batches=["j/new","j/ready"].map(path=>({version:1 as const,purpose:"stage-fresh-immutable-artifact-inputs"as const,roots:[path],files:[{root:0,path:"package.json",bytes:2,sha256:sha(bytes),data:"e30="}]}));
 const command={version:1,purpose:"stage-missing-immutable-artifact-inputs",group:{version:1,purpose:"stage-immutable-artifact-input-group",batches},retainedRoots:["j/ready"]};
 expect(admit(command)).toBe(true);
 expect(()=>readNativeProtectedArtifactInputStageV1({...command,retainedRoots:["j/foreign"]})).toThrow("exact-ordered-retained-roots-and-an-absent");
 expect(()=>readNativeProtectedArtifactInputStageV1({...command,retainedRoots:["j/new","j/ready"]})).toThrow("exact-ordered-retained-roots-and-an-absent");
 try{
  for(const row of selectiveStage){
   const tree=new Map<string,string>([["","dir"],["j","dir"]]),events:string[]=[];
   if(row.retained!=="missing"){tree.set("j/ready","dir");tree.set("j/ready/package.json",row.retained==="valid"?bytes:"[]");}
   if(row.occupied)tree.set("j/new","dir");
   const lease=fixtureReadWriter(),parent={},token={},actual={publish:async()=>{},yieldContinuation:async()=>{}},scope={...lease.scope,pending:new Set(),read:{root:"/image",port:{check:()=>{}}},terminalPending:true,control:actual},held={parent,scope,expected:{action:"retain-allocation-payload",allocation:{bytes:16}}};
   const makePath=(path:string,name:string)=>path?path+"/"+name:name;
   const identity=(path:string)=>({dev:1n,path});
   const directory=(path:string)=>({
    stat:()=>identity(path),sync:async()=>{},
    entry:async(name:string)=>{const child=makePath(path,name),value=tree.get(child);return value===undefined?null:{...identity(child),kind:value==="dir"?"directory":"file",nlink:1n,size:BigInt(value.length)};},
    withNewDirectory:async(name:string,body:Function)=>{const child=makePath(path,name);expect(tree.has(child)).toBe(false);events.push("mkdir:"+child);tree.set(child,"dir");return body(directory(child));},
    withNewFile:async(name:string,body:Function)=>{const child=makePath(path,name);expect(tree.has(child)).toBe(false);events.push("write:"+child);return body({sync:()=>{},stat:()=>({dev:1n,nlink:1n,size:BigInt(tree.get(child)!.length)}),write:(value:string)=>tree.set(child,value)});},
   });
   const resolveDirectory=(path:string)=>{if(tree.get(path)!=="dir")throw Error("Actual directory required at "+path);return directory(path);};
   const ports={
    ...lease.ports,hostAvailableOrFreeBytesV1:()=>2**30,readNativeProtectedArtifactInputStageV1,protectedArtifactInputReservationsV1:new WeakMap(),artifactRetirementStartedV1:new WeakSet(),protectedArtifactInputGroupCompletionsV1:new WeakMap(),
    requireArtifactRetirementOwnerV1:()=>held,requireProtectedMaintenanceScopeV1:()=>scope,
    flattenProtectedArtifactInputGroupV1:(group:typeof command.group)=>({roots:group.batches.flatMap(batch=>batch.roots),files:group.batches.flatMap((batch,root)=>batch.files.map(file=>({...file,root})))}),
    protectedArtifactInputGroupLimitsV1:()=>({maximumDirectories:16,maximumPathUnits:256,maximumObservationBytes:1024,chunkBytes:32}),
    runProtectedMaintenanceOperationV1:async(_:unknown,__:unknown,body:Function)=>body(scope,actual),verifyProtectedArtifactInputGroupBytesV1:async()=>sha(bytes),protectedArtifactInputWorkAllowanceV1:()=>1000,protectedArtifactInputChunkV1:()=>({}),freemem:()=>1024,
    requireIssuedResourceControlRefinementV1:()=>{},requireProtectedArtifactPolicyV1:()=>{},
    withProtectedArtifactInputJournalV1:async(_:unknown,__:unknown,body:Function)=>body(),withArtifactRelativeDirectoryV1:async(_:unknown,check:()=>void,body:Function)=>{check();return body(directory(""));},
    withProtectedArtifactInputDirectoryV1:async(_:unknown,parts:string[],body:Function)=>body(resolveDirectory(parts.join("/"))),
    visitProtectedArtifactInputDirectoriesV1:async(_:unknown,paths:Iterable<string>,visit:Function)=>{for(const path of paths)await visit(path,resolveDirectory(path));},
    protectedArtifactInputAnchorV1:(value:{path:string})=>value.path,protectedArtifactInputStampV1:(value:{path:string})=>value.path,
    copyProtectedArtifactInputV1:async(file:{write:(value:string)=>void},encoded:string)=>{const value=Buffer.from(encoded,"base64").toString();file.write(value);return value.length;},
    verifyProtectedArtifactInputFilesV1:async(_:unknown,manifest:{roots:string[];files:{root:number;path:string;sha256:string}[]})=>{
     for(const file of manifest.files){const root=manifest.roots[file.root]!;events.push("verify:"+root);if(sha(tree.get(root+"/"+file.path)??"")!==file.sha256)throw Error("Immutable input hash mismatch");}
    },
   };
   const {stage,read}=new Function(...Object.keys(ports),code)(...Object.values(ports));
   const prior=tree.get("j/ready/package.json");
   let receipt:unknown;try{receipt=await stage(token,actual,command);}catch(error){if(row.created)throw error;}
   const oracle=db.query("select ?1='valid' and not ?2 accepted").get(row.retained,Number(row.occupied))as{accepted:number};
   expect(Boolean(receipt),row.id).toBe(row.created);expect(Boolean(receipt),row.id).toBe(Boolean(oracle.accepted));
   expect(tree.get("j/ready/package.json"),row.id).toBe(prior);
   expect(events.filter(event=>event.startsWith("write:")),row.id).toEqual(row.created?["write:j/new/package.json"]:[]);
   if(receipt){
    expect(events.indexOf("verify:j/ready")).toBeLessThan(events.indexOf("mkdir:j/new"));
    expect(await read(receipt,actual,true,0)).toMatchObject({roots:2,installedQualified:false});
    expect(()=>read(receipt,actual,true,1)).toThrow("Observed current inputs do not grant fresh staging");
    expect(()=>read(receipt,actual,true)).toThrow("Observed current inputs do not grant fresh staging");
   }
  }
 }finally{db.close();}
});
test("actual private group receipt does not turn existing observation into fresh staging",async()=>{const path=decodeURI(new URL("../../🌐️platform/🟦️.ts",import.meta.url).pathname),db=new Database(":memory:");try{for(const row of groupFreshness){const lease=fixtureReadWriter(),receipt=Object.freeze({sourceReceipt:true}),scope={...lease.scope,pending:new Set(),control:{sourceControl:true},read:{root:"/root",port:{check:()=>{}}}},held={parent:{sourceParent:true},scope},completion={held,freshRoots:new Set(row.observed?[]:[0]),manifest:{roots:["j/current"]},directories:new Map(),files:new Map(),observation:{installedQualified:false}},ports={...lease.ports,protectedArtifactInputGroupCompletionsV1:new WeakMap([[receipt,completion]]),requireProtectedMaintenanceScopeV1:()=>scope,runProtectedMaintenanceOperationV1:async(_parent:unknown,_control:unknown,body:Function)=>body(scope,scope.control),protectedArtifactInputGroupLimitsV1:()=>({chunkBytes:32}),protectedArtifactInputWorkAllowanceV1:()=>10,requireIssuedResourceControlRefinementV1:()=>{},withProtectedArtifactInputJournalV1:async(_held:unknown,_actual:unknown,body:Function)=>body(),withArtifactRelativeDirectoryV1:async(_root:string,check:()=>void,body:Function)=>{check();return body({});},verifyProtectedArtifactInputFilesV1:async()=>{}},run=new Function(...Object.keys(ports),ts.transpileModule(["requireProtectedArtifactInputGroupOwnerV1","readProtectedArtifactInputGroupOwnedV1","withProtectedArtifactReadRootV1"].map(name=>extract(path,name)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return readProtectedArtifactInputGroupOwnedV1;")(...Object.values(ports));let accepted=true;try{expect(await run(row.copied?{...receipt}:receipt,scope.control,row.fresh)).toBe(completion.observation);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(accepted,row.id).toBe(Boolean((db.query("select not ?3 and (not ?1 or not ?2) accepted").get(Number(row.fresh),Number(row.observed),Number(row.copied))as{accepted:number}).accepted));}}finally{db.close();}});

import budgetPorts from"./budget-ports.json";
import{readNativeStorageFundedArtifactUsageV1,readNativeStorageObservedArtifactUsageV1}from"../../../💰️funding/📏️usage/🟦️.ts";
test("actual protected producer measures directory usage freshly against its retained allocation",async()=>{const path=decodeURI(new URL("../../🌐️platform/🟦️.ts",import.meta.url).pathname),db=new Database(":memory:");try{for(const row of budgetPorts){const token=Object.freeze({sourceToken:true}),controller=new AbortController(),actual={signal:controller.signal,publish:async()=>{},yieldContinuation:async()=>{}},scope={pending:new Set(),options:{directory:"/partition",filesystemBytes:36},control:actual,read:{root:"/partition/m",port:{check:()=>{}}}},held={parent:{sourceParent:true},scope,expected:{action:"retain-allocation-payload",allocation:{id:"1".repeat(32),bytes:8}}};let fresh=0;const ports={requireArtifactRetirementOwnerV1:(value:unknown)=>{expect(value).toBe(token);return held;},runProtectedMaintenanceOperationV1:async(_parent:unknown,_phase:unknown,body:Function)=>body(scope,actual),withProtectedArtifactInputJournalV1:async(_held:unknown,_phase:unknown,body:Function)=>body(),requireProtectedArtifactPolicyV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},nativeStorageMountedAtV1:()=>row.mounted,nativeStoragePublicationV1:()=>({freshUsedBytes:async(_root:string,maximum:number,signal:AbortSignal)=>{expect(maximum).toBe(8);if(row.mounted)return row.bytes;expect(signal).toBe(actual.signal);fresh++;return row.bytes;}}),readNativeStorageFundedArtifactUsageV1},run=new Function(...Object.keys(ports),ts.transpileModule(extract(path,"measureProtectedArtifactFundingV1")+"\n"+extract(path,"measureNativePlatformProtectedArtifactFundingV1"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return measureNativePlatformProtectedArtifactFundingV1;")(...Object.values(ports));let accepted=true;try{await run(token,actual);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accept);expect(fresh,row.id).toBe(Number(!row.mounted));expect(accepted,row.id).toBe(Boolean((db.query("select ?<=8 accepted").get(row.bytes)as{accepted:number}).accepted));}}finally{db.close();}});

import receiptFunding from"./receipt-funding.json";
import receiptFundingSchema from"./receipt-funding.schema.json";
test("completed input receipt retains only same-scope readonly funding custody after one-shot staging",async()=>{
 expect(new Ajv({strict:true}).validate(receiptFundingSchema,receiptFunding)).toBe(true);
 const path=decodeURI(new URL("../../🌐️platform/🟦️.ts",import.meta.url).pathname),db=new Database(":memory:");
 try{for(const row of receiptFunding){
  const token=Object.freeze({}),receipt=Object.freeze({}),actual={signal:new AbortController().signal,publish:async()=>{},yieldContinuation:async()=>{}},scope={pending:new Set(row.pending?[1]:[]),options:{directory:"/partition"},read:{root:"/partition/m",port:{check:()=>{}}}},held={parent:Object.freeze({}),scope,expected:{action:row.action,allocation:{id:"1".repeat(32),bytes:8}}},completed={held},events:string[]=[],ports={protectedArtifactMaintenanceV1:new WeakMap([[token,held]]),artifactRetirementStartedV1:new WeakSet([token]),protectedArtifactInputGroupCompletionsV1:new WeakMap(row.receipt?[[receipt,completed]]:[]),requireProtectedMaintenanceScopeV1:()=>{if(!row.live)throw Error("Closed parent");return row.sameScope?scope:{};},readProtectedArtifactInputGroupOwnedV1:async()=>{events.push("inputs");if(!row.files)throw Error("Changed inputs");},runProtectedMaintenanceOperationV1:async(_parent:unknown,phase:unknown,body:Function)=>{expect(phase).toBe(actual);return body(scope,actual);},withProtectedArtifactInputJournalV1:async(_held:unknown,_phase:unknown,body:Function)=>{expect(_held).toBe(held);events.push("journal");return body();},requireProtectedArtifactPolicyV1:()=>{},requireIssuedResourceControlRefinementV1:()=>{},nativeStorageMountedAtV1:()=>false,nativeStoragePublicationV1:()=>({freshUsedBytes:async()=>{events.push("measure");return row.bytes;}}),readNativeStorageFundedArtifactUsageV1,readNativeStorageObservedArtifactUsageV1},names=["requireArtifactRetirementOwnerV1","requireProtectedArtifactInputGroupOwnerV1","measureProtectedArtifactFundingV1","completedArtifactFundingV1","measureNativePlatformProtectedArtifactInputGroupFundingV1","observeNativePlatformProtectedArtifactInputGroupFundingV1"],run=new Function(...Object.keys(ports),ts.transpileModule(names.map(name=>extract(path,name)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return {measure:measureNativePlatformProtectedArtifactInputGroupFundingV1,observe:observeNativePlatformProtectedArtifactInputGroupFundingV1,mutation:requireArtifactRetirementOwnerV1};")(...Object.values(ports));
  expect(()=>run.mutation(token,actual),row.name+" consumed mutation").toThrow("Live unused actual current artifact owner required");
  let accepted=true;try{const first=await run.measure(receipt,actual),second=await run.measure(receipt,actual);expect(first).toEqual(second);expect(first.bytes).toBe(row.bytes);expect(first.authority).toBe(false);}catch{accepted=false;}
  const oracle=db.query("select ? and ? and ? and ?='retain-allocation-payload' and not ? and ? and ?<=8 accepted").get(Number(row.receipt),Number(row.live),Number(row.sameScope),row.action,Number(row.pending),Number(row.files),row.bytes)as{accepted:number};
  expect(accepted,row.name).toBe(row.accept);expect(accepted,row.name+" SQLite").toBe(Boolean(oracle.accepted));if(accepted)expect(events).toEqual(["inputs","journal","measure","inputs","journal","measure"]);else if(!row.receipt||!row.live||!row.sameScope)expect(events).toEqual([]);
  const observedAllowed=db.query("select ? and ? and ? and ?='retain-allocation-payload' and not ? and ? accepted").get(Number(row.receipt),Number(row.live),Number(row.sameScope),row.action,Number(row.pending),Number(row.files))as{accepted:number};
  if(observedAllowed.accepted)expect(await run.observe(receipt,actual)).toMatchObject({bytes:row.bytes,maximumBytes:8,authority:false});
  else await expect(run.observe(receipt,actual)).rejects.toThrow();
 }}finally{db.close();}
});

import{AsyncLocalStorage}from"node:async_hooks";
import readerQuiescence from"./reader-quiescence.json";
import readerQuiescenceSchema from"./reader-quiescence.schema.json";
test("actual maintenance reader pending lifetime requires completed group checks outside drained reads",async()=>{
 expect(new Ajv({strict:true}).validate(readerQuiescenceSchema,readerQuiescence)).toBe(true);
 const path=decodeURI(new URL("../../🌐️platform/🟦️.ts",import.meta.url).pathname),callerPath=join(library,"⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts"),db=new Database(":memory:");
 try{for(const row of readerQuiescence){
  const events:string[]=[];const lease=fixtureReadWriter(),actual=Object.freeze({sourceControl:true}),parent=Object.freeze({}),receipt=Object.freeze({}),scope={...lease.scope,live:true,accepting:true,control:actual,pending:new Set<Promise<unknown>>(),failures:[]as unknown[],read:{root:"/root",backing:Object.freeze({}),associations:[],port:{check:(phase:unknown)=>expect(phase).toBe(actual),withOperation:(_phase:unknown,body:Function)=>Promise.resolve().then(()=>body(actual))}}},held={parent,scope},completed={held,freshRoots:new Set([0]),manifest:{roots:["j/current"]},directories:new Map(),files:new Map(),observation:{installedQualified:false}},ports={...lease.ports,protectedMaintenanceParentsV1:new WeakMap([[parent,scope]]),protectedMaintenanceFramesV1:new AsyncLocalStorage<Map<object,{live:boolean}>>(),protectedArtifactInputGroupCompletionsV1:new WeakMap([[receipt,completed]]),storageSchema,requireIssuedResourceControlRefinementV1:(original:unknown,phase:unknown)=>{expect(original).toBe(actual);if(phase!==actual)throw Error("Foreign original control");},protectedParentFailureV1:(failures:unknown[],error:unknown)=>failures.push(error),protectedArtifactInputGroupLimitsV1:()=>({chunkBytes:32}),protectedArtifactInputWorkAllowanceV1:()=>10,withProtectedArtifactInputJournalV1:async(_held:unknown,_phase:unknown,body:Function)=>body(),withArtifactRelativeDirectoryV1:async(_root:string,check:()=>void,body:Function)=>{check();return body({});},verifyProtectedArtifactInputFilesV1:async()=>{events.push("inputs");}},names=["requireProtectedMaintenanceScopeV1","runProtectedMaintenanceOperationV1","withNativePlatformProtectedMaintenanceReadV1","requireProtectedArtifactInputGroupOwnerV1","readProtectedArtifactInputGroupOwnedV1","withProtectedArtifactReadRootV1"],run=new Function(...Object.keys(ports),ts.transpileModule(names.map(name=>extract(path,name)).join("\n")+"\nconst dependencyMaintenanceNative={withNativePlatformProtectedMaintenanceReadV1,readNativePlatformProtectedArtifactInputGroupV1:(receipt,control)=>readProtectedArtifactInputGroupOwnedV1(receipt,control,false)};\n"+["createRepositoryDependencyProducerArtifactPhaseV1","withRepositoryDependencyProducerArtifactReadV1"].map(name=>extract(callerPath,name)).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText+";return {read:withNativePlatformProtectedMaintenanceReadV1,group:readProtectedArtifactInputGroupOwnedV1,phase:createRepositoryDependencyProducerArtifactPhaseV1,producerRead:withRepositoryDependencyProducerArtifactReadV1};")(...Object.values(ports)),accepted:boolean[]=[];
  const group=async()=>{const pending=scope.pending.size;let allowed=true;try{expect(await run.group(receipt,actual,false)).toBe(completed.observation);}catch(error){allowed=false;expect(String(error)).toContain("Quiescent immutable input completion required");}const expected=(db.query("select ?=0 accepted").get(pending)as{accepted:number}).accepted;expect(allowed,row.name+" actual pending "+pending).toBe(Boolean(expected));accepted.push(allowed);};
  if(row.requests.includes("before"))await group();
  let entered!:()=>void,release!:()=>void;const ready=new Promise<void>(resolve=>{entered=resolve;}),gate=new Promise<void>(resolve=>{release=resolve;}),checks:Array<()=>void>=[];
  const reading=run.read(parent,actual,async(read:{root:string;check:()=>void},phase:unknown)=>{expect(phase).toBe(actual);expect(read.root).toBe("/root");read.check();checks.push(read.check);expect(scope.pending.size).toBe(1);entered();if(row.requests.includes("inside"))await group();await gate;read.check();});
  await ready;if(row.requests.includes("concurrent"))await group();expect(scope.pending.size).toBe(1);release();await reading;expect(scope.pending.size).toBe(0);expect(()=>checks[0]!()).toThrow("Maintenance read callback released");
  if(row.requests.includes("after"))await group();expect(scope.pending.size).toBe(0);expect(scope.failures).toEqual([]);expect(accepted,row.name).toEqual(row.accepted);
  const phase=run.phase(Object.freeze({}),actual,()=>{});phase.accept(receipt);events.length=0;let escaped!:{check:(phase:unknown)=>void};
  const value=await run.producerRead(parent,actual,phase,"/root",Object.freeze({}),()=>{},async(context:{check:(phase:unknown)=>void;recheck:(phase:unknown)=>Promise<void>})=>{events.push("body");expect(scope.pending.size).toBe(1);context.check(actual);await context.recheck(actual);escaped=context;expect(events).toEqual(["inputs","body"]);return "actual producer value";});
  expect(value).toBe("actual producer value");expect(events).toEqual(["inputs","body","inputs"]);expect(scope.pending.size).toBe(0);expect(()=>escaped.check(actual)).toThrow("Funded producer Source reader closed");
 }}finally{db.close();}
});

import bootCollectionVectors from "./boot.json";
import bootCollectionSchema from "./boot.schema.json";
import {bindPublishedNativeImageMountDirectoryV1} from "../../../🌐️platform/📋️contract/📂️mount/🟦️.ts";

test("mounted Rust collection requires bound ancestry and a unique kernel mapping across a boot", async () => {
 expect(new Ajv({strict:true}).validate(bootCollectionSchema,bootCollectionVectors)).toBe(true);
 const db=new Database(":memory:");
 try {
  for (const row of bootCollectionVectors) {
   const directory={isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino:2n};
   const backing={isFile:()=>true,isSymbolicLink:()=>false,dev:BigInt(row.currentDevice),ino:3n,size:8n,nlink:1n};
   const root={...directory,dev:4n,ino:5n};
   const receipt={version:1,bootSession:row.earlierBoot?"prior":"current",dev:row.publishedDevice,ino:row.inode,
    size:row.size,ancestry:["2"],filesystemBytes:8,maximumPhysicalBytes:32,
    mountDirectory:{dev:String(row.publishedMountDevice),ino:"9",mode:16877}};
   const mapping={"image-path":row.kernel==="foreign"?"/other/fixed.dir":"/image/fixed.dir",
    "system-entities":[{"mount-point":"/image/m","dev-entry":"/dev/disk1s2"}]};
   const information={images:row.kernel==="duplicate"?[mapping,mapping]:[mapping]};
   const record={stamp:"current",bytes:Buffer.from(JSON.stringify(receipt))};
   const ports={exports:{},join,process:{platform:"darwin"},
    lstatSync:(path:string)=>path.endsWith("fixed.dir")?backing:path.endsWith("/m")?root:directory,
    nativeStatfsSyncV1:()=>({blocks:BigInt(row.capacity),bsize:1n}),
    nativeStorageBackendOfDirectoryV1:()=>({backingFilename:"fixed.dir"}),nativeStorageMountedAtV1:()=>true,
    nativeImageRootV1:()=>"/image/m",nativeImageAttachedV1:()=>true,nativeImageBackingAllocatedBytesV1:()=>8n,
    readNativeImageRetirementFileV1:()=>record,nativeStoragePublicationReceiptViolationsV1:()=>[],nativeStoragePublicationV1:()=>({fundingEnvelopeBytes:()=>undefined,information:async()=>information}),
    createHash:()=>({update:()=>({digest:()=>"a".repeat(64)})}),readNativeImagePublicationRequestV1:(value:unknown)=>value,
    bindPublishedNativeImageMountDirectoryV1,captureNativeImageBackingAncestryV1:()=>()=>{},
    readNativeImageAncestryV1:()=>row.ancestry?["2"]:["999"],
    requireNativeImageAncestryBindingV1:({published,current}:{published:string[];current:string[]})=>{
     if(published.join("/")!==current.join("/"))throw Error("Wrong ancestry");
    },
    readNativeBootSessionV1:async()=>"current"};
   const oracle=db.query("select (?=1 or ?) and ?=? and ?=3 and ?=8 and ? and ?='exact' and ?=8 admit")
    .get(row.publishedDevice,row.earlierBoot,row.publishedDevice,row.publishedMountDevice,row.inode,row.size,row.ancestry,row.kernel,row.capacity) as {admit:number};
   expect(Boolean(oracle.admit),row.case).toBe(row.admitted);
   let admitted=false;
   try {
    const result=await capture(ports,"captureMountedNativeImagePublicationV1")({directory:"/image",maximumPhysicalBytes:32},()=>{},{});
    expect(result.initialState).toBe("mounted");
    expect(result.backing.dev).toBe("1");
    admitted=true;
   } catch {}
   expect(admitted,row.case).toBe(row.admitted);
  }
 } finally {db.close();}
});


test("held directory publication remaps only the exact original placeholder",()=>{
 const rows=require("./directory-remap.json"),shape=require("./directory-remap.schema.json"),db=new Database(":memory:");expect(new Ajv({strict:true}).validate(shape,rows)).toBe(true);
 for(const row of rows){const directory={isDirectory:()=>true,isSymbolicLink:()=>false,dev:1n,ino:2n},backing={isFile:()=>true,isSymbolicLink:()=>false,nlink:1n,dev:1n,ino:3n,size:64n},root={...directory,ino:5n},mount={dev:"9",ino:"12",mode:16877},record={bytes:Buffer.from(JSON.stringify({version:1,dev:9,ino:row.inode?3:30,size:64,filesystemBytes:100,maximumPhysicalBytes:128,mountDirectory:mount}))},ports={exports:{},join,process:{platform:"darwin"},lstatSync:(p:string)=>p.endsWith("fixed.dir")?backing:p.endsWith("/m")?root:directory,nativeStorageBackendOfDirectoryV1:()=>({id:row.directory?"directory-partition":"mounted-image",backingFilename:"fixed.dir"}),nativeStorageMountedAtV1:()=>!row.directory,nativeImageRootV1:()=>"/image/m",nativeImageAttachedV1:()=>true,nativeImageBackingAllocatedBytesV1:()=>64n,readNativeImageRetirementFileV1:()=>record,nativeStoragePublicationReceiptViolationsV1:()=>[],readNativeDirectoryAnchorFileV1:()=>({underlying:{...mount,ino:row.anchor?"12":"13",mode:row.typeMatch?16877:33188},filesystemBytes:row.geometryMatch?100:101,maximumPhysicalBytes:128}),observeNativeDirectoryStateV1:()=>{if(row.pending)throw Error("pending");return row.placeholder?"attached":"inactive"},createHash:()=>({update:()=>({digest:()=>"a".repeat(64)})}),readNativeImagePublicationRequestV1:(x:unknown)=>x,refuseNativeBuildV1:()=>Error("refused")};let accepted=false;try{const read=capture(ports,"readObservedNativeImagePublicationV1");const observed=read({directory:"/image",maximumPhysicalBytes:128},()=>{},row.held);observed.verify();accepted=true;}catch{}const oracle=db.query("select ? and ? and (not ? or (? and ? and ? and ? and not ?)) as accepted").get(row.held,row.inode,row.directory,row.placeholder,row.anchor,row.typeMatch,row.geometryMatch,row.pending) as {accepted:number};expect(accepted,row.id).toBe(row.accepted);expect(accepted,row.id).toBe(Boolean(oracle.accepted));}db.close();
});
