import{join,resolve}from"node:path";
import{constants}from"node:fs";
import{lstat,open}from"node:fs/promises";
import{checkoutSnapshotOfV1,checkoutSnapshotProtocolV1,checkoutSnapshotRootOfV1,withExistingCheckoutSnapshotV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import checkoutSchema from"../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json"with{type:"json"};
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImageV1,nxAuthorizerCapturedByteLengthV1,nxAuthorizerCapturedHeldV1,nxAuthorizerCapturedStructureV1,nxAuthorizerCapturedHolesV1,nxAuthorizerCapturedImportsV1,requireNxAuthorizerCapturedEntrypointsV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{withNxAuthorizerReadSessionV1,type NxAuthorizerReadSessionV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{nxAuthorizerMemoBaseV1,nxAuthorizerMemoFileV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
import{buildSourceClosureStreamLoaderV1}from"../../📥️source/🔏️closure/🟦️.ts";
import{buildSourceCapacityV1,buildSourceSnapshotRowBytesV1}from"../../📥️source/🔏️closure/📏️capacity/🟦️.ts";
import closureSchema from"../../📥️source/🔏️closure/🧬️schema/🔣️.json"with{type:"json"};
import{sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1}from"../🟦️.ts";
import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,type SealedCandidateV1,type SealedResolutionV1,type SealedStagedV1,type SealedCommittedV1}from"../📤️promotion/🟦️.ts";

/** 🪟️ The roots of an isolated capture: the owner-held source is only read and the staged images go to a private store, which must be another directory and only ever receives staged candidates (never a shared pointer), else the capture is refused.
 * @see ./🧪️tests/roots.json */
export function isolatedSealedRootsV1(source:string,store:string,stage:boolean):Readonly<{source:string;store:string}>{
 if(!stage||source===store)throw Error("Isolated staged capture into a separate store required");
 return Object.freeze({source,store});
}
/** 🕰️ When each read generation first began to capture: the stamp of a file that changed after it is never taken as the stamp of the bytes the generation read. */
/** 🧷️ The capture options of one promotion: a workspace-source capture never touches the ordinary installed memo (the authorizer refuses the pair), every other capture is served by it.
 * @see ../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts `NxAuthorizerCaptureOptionsV1` */
export function sealedCaptureOptionsV1(workspaceSources:boolean|undefined,memo:string):Readonly<{installed:true;workspaceSources:true}|{installed:true;memo:{file:string}}>{return workspaceSources===true?{installed:true,workspaceSources:true}:{installed:true,memo:{file:memo}};}
/** 📍️ Locates a candidate origin; the snapshot owner must still authenticate it. */
export function sealedRetainedOriginV1(root:string,receipt:unknown):string|undefined{
 if(receipt===null||typeof receipt!=="object"||typeof (receipt as{origin?:unknown}).origin!=="string")return;
 const origin=(receipt as{origin:string}).origin;
 return checkoutSnapshotOfV1(root,origin)?origin:undefined;
}

/** 📸️ Holds an authenticated retained checkout while selecting its workspace sources. */
export async function withSealedCaptureSourceV1<T>(root:string,signal:AbortSignal,body:(held:Readonly<{root:string;origin:string;digest:string}>|undefined)=>Promise<T>):Promise<T>{
 const workspace=resolve(root);
 if(checkoutSnapshotRootOfV1(workspace)!==workspace)return body(undefined);
 signal.throwIfAborted();
 let receipt:unknown;
 try{
  const file=join(workspace,checkoutSnapshotProtocolV1().receiptName),facts=await lstat(file),limit=checkoutSchema.definitions.ReusePolicy.const.maximumReceiptBytes;
  if(!facts.isFile()||facts.isSymbolicLink()||facts.size>limit)return body(undefined);
  const handle=await open(file,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  try{const bytes=Buffer.alloc(limit+1),read=await handle.read(bytes,0,bytes.length,0);if(read.bytesRead>limit)return body(undefined);receipt=JSON.parse(bytes.subarray(0,read.bytesRead).toString("utf8"));}finally{await handle.close();}
 }catch(error){signal.throwIfAborted();return body(undefined);}
 signal.throwIfAborted();
 const origin=sealedRetainedOriginV1(workspace,receipt);
 if(origin===undefined)return body(undefined);
 return withExistingCheckoutSnapshotV1(origin,workspace,signal,async held=>body(Object.freeze({root:held.root,origin:held.origin,digest:held.digest})));
}

const generationStartsV1=new WeakMap<object,number>();
/** 🔁️ Promotes the live tree of a workspace to the sealed snapshot of the one entry, from LIVE code and without an invocation envelope: the front-door trampoline calls this when the tree drifted, so a bug or a half-finished edit in the promoter can only stop a promotion (the last good snapshot keeps running and the failure is reported) and can never stop a command, and a promoter that is itself fixed in the live tree is used the moment it is fixed (a sealed promoter could not heal itself). It captures like the compiler capture does (same closure, same file rows, same memo), then lets the store decide: re-check after the lock, parse, boot, publish.
 * @see ../🟦️.ts the store, ../📤️promotion/🟦️.ts the protocol, ../🚦️trampoline/🟦️.ts the caller */
export async function promoteLiveTreeV1(root:string,entry:string,environment:Readonly<Record<string,string|undefined>>,write:(text:string)=>void,signal?:AbortSignal,options:Readonly<{stage?:boolean;generation?:NxAuthorizerReadSessionV1;isolatedStore?:string;current?:boolean;commandStartedMs?:number;workspaceSources?:boolean;step?:(name:string)=>void|Promise<void>;due?:()=>Promise<void>;summary?:boolean}>={}):Promise<SealedResolutionV1>{
 const workspace=resolve(root),roots=options.isolatedStore===undefined?{source:workspace,store:workspace}:isolatedSealedRootsV1(workspace,options.isolatedStore,options.stage===true),store=sealedEntryOfV1(roots.store,entry,undefined,roots.source),memo=nxAuthorizerMemoFileV1(nxAuthorizerMemoBaseV1(environment),workspace,entry,true);
 const generationStartedMs=options.generation===undefined?undefined:generationStartsV1.get(options.generation)??Date.now();
 if(options.generation!==undefined&&!generationStartsV1.has(options.generation))generationStartsV1.set(options.generation,generationStartedMs!);
 return withSealedCaptureSourceV1(workspace,signal??new AbortController().signal,async retained=>{
 const capture=async(stop:AbortSignal,proven?:(path:string)=>Uint8Array|undefined):Promise<SealedCandidateV1>=>{
  const read=()=>captureNxAuthorizerSourcesV1(workspace,entry,stop,{...sealedCaptureOptionsV1(options.workspaceSources===true||retained!==undefined,memo),...proven?{proven}:{}}),captured=await(options.generation===undefined?read():withNxAuthorizerReadSessionV1(options.generation,read)),policy=closureSchema.definitions.Policy.const;
  const manifest=captured.manifest.sources,imports=nxAuthorizerCapturedImportsV1(workspace,captured);
  let total=0,projected=Buffer.byteLength(JSON.stringify({version:1,root:workspace,entry,files:[]}));
  requireNxAuthorizerCapturedEntrypointsV1(captured,environment);
  for(const [index,row] of manifest.entries()){
   stop.throwIfAborted();
   const bytes=nxAuthorizerCapturedByteLengthV1(captured,row.path);
   if(bytes===undefined||join(workspace,row.path).length>sealedPolicyV1.maximumPathCharacters||bytes>policy.maximumFileBytes)throw Error(sealedTextV1(sealedLanguagesV1(),"compilerImageBounded"));
   total+=bytes;projected+=buildSourceSnapshotRowBytesV1({...row,imports:imports.get(row.path)!},bytes)+(index===0?0:1);
   if(!buildSourceCapacityV1(manifest.length,total,projected))throw Error(sealedTextV1(sealedLanguagesV1(),"compilerClosureBounded"));
  }
  const files=manifest.map(row=>{stop.throwIfAborted();return Object.freeze({...row,size:nxAuthorizerCapturedByteLengthV1(captured,row.path)!,imports:imports.get(row.path)!,bytes:()=>nxAuthorizerCapturedImageV1(captured,row.path)});});
  const stored=nxAuthorizerCapturedStructureV1(captured),kept=[...nxAuthorizerCapturedHeldV1(captured)].map(([path,live])=>({path,bytes:()=>Buffer.from(live)}));
  if(!stored)throw Error("Complete captured authorizer directory structure required");
  const holes=nxAuthorizerCapturedHolesV1(captured);
  return{snapshot:Object.freeze({version:1 as const,root:workspace,entry,files:Object.freeze(files)}),...(kept.length?{held:kept}:{}),...(holes.length?{holes}:{}),...(stored?{structure:{directories:stored.directories,observations:stored.observations}}:{})};
 };
 return resolveSealedImplementationV1(workspace,store,{capture,loader:buildSourceClosureStreamLoaderV1,environment,...(signal?{signal}:{}),...(options.stage?{stage:true}:{}),...(options.current?{current:true}:{}),...(options.commandStartedMs!==undefined?{commandStartedMs:options.commandStartedMs}:{}),...(options.step?{step:options.step}:{}),...(options.due?{due:options.due}:{}),...(options.summary?{summary:true}:{}),...(generationStartedMs!==undefined?{generation:true,generationStartedMs}:{}),write});
 });
}

/** 🧪️ Moves the pointer of a candidate that {@link promoteLiveTreeV1} staged (`stage`), after the suites passed against it; `moved` when a peer promoted meanwhile. */
export const commitStagedLiveTreeV1=<T extends SealedStagedV1>(root:string,entry:string,staged:T,environment:Readonly<Record<string,string|undefined>>,write:(text:string)=>void,tested:Readonly<Record<string,unknown>>|null,signal?:AbortSignal):Promise<SealedCommittedV1<T>>=>commitStagedSealedV1(resolve(root),sealedEntryOfV1(resolve(root),entry),staged,{environment,write,tested,...signal===undefined?{}:{signal}});

/** 🧹️ Rolls back a staged candidate: the pointer was never moved, the unreferenced snapshot and receipt are removed. */
export const discardStagedLiveTreeV1=(root:string,entry:string,staged:SealedStagedV1):boolean=>discardStagedSealedV1(sealedEntryOfV1(resolve(root),entry),staged);
