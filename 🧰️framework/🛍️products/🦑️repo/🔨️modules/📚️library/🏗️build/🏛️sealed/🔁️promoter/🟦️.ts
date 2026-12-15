import{join,resolve}from"node:path";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1,requireNxAuthorizerEntrySitesDeclaredV1,requireNxAuthorizerWorkerRolesDispatchedV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import{withNxAuthorizerReadSessionV1,type NxAuthorizerReadSessionV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{nxAuthorizerMemoBaseV1,nxAuthorizerMemoFileV1,readNxAuthorizerMemoV1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
import{buildSourceClosureStreamLoaderV1}from"../../📥️source/🔏️closure/🟦️.ts";
import closureSchema from"../../📥️source/🔏️closure/🧬️schema/🔣️.json"with{type:"json"};
import{sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1}from"../🟦️.ts";
import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,type SealedCandidateV1,type SealedResolutionV1}from"../📤️promotion/🟦️.ts";

/** 🪟️ The roots of an isolated capture: the owner-held source is only read and the staged images go to a private store, which must be another directory and only ever receives staged candidates (never a shared pointer), else the capture is refused.
 * @see ./🧪️tests/roots.json */
export function isolatedSealedRootsV1(source:string,store:string,stage:boolean):Readonly<{source:string;store:string}>{
 if(!stage||source===store)throw Error("Isolated staged capture into a separate store required");
 return Object.freeze({source,store});
}
/** 🕰️ When each read generation first began to capture: the stamp of a file that changed after it is never taken as the stamp of the bytes the generation read. */
const generationStartsV1=new WeakMap<object,number>();
/** 🔁️ Promotes the live tree of a workspace to the sealed snapshot of the one entry, from LIVE code and without an invocation envelope: the front-door trampoline calls this when the tree drifted, so a bug or a half-finished edit in the promoter can only stop a promotion (the last good snapshot keeps running and the failure is reported) and can never stop a command, and a promoter that is itself fixed in the live tree is used the moment it is fixed (a sealed promoter could not heal itself). It captures like the compiler capture does (same closure, same file rows, same memo), then lets the store decide: re-check after the lock, parse, boot, publish.
 * @see ../🟦️.ts the store, ../📤️promotion/🟦️.ts the protocol, ../🚦️trampoline/🟦️.ts the caller */
export async function promoteLiveTreeV1(root:string,entry:string,environment:Readonly<Record<string,string|undefined>>,write:(text:string)=>void,signal?:AbortSignal,options:Readonly<{stage?:boolean;generation?:NxAuthorizerReadSessionV1;isolatedStore?:string;current?:boolean;commandStartedMs?:number;workspaceSources?:boolean;step?:(name:string)=>void|Promise<void>}>={}):Promise<SealedResolutionV1>{
 const workspace=resolve(root),roots=options.isolatedStore===undefined?{source:workspace,store:workspace}:isolatedSealedRootsV1(workspace,options.isolatedStore,options.stage===true),store=sealedEntryOfV1(roots.store,entry),memo=nxAuthorizerMemoFileV1(nxAuthorizerMemoBaseV1(environment),workspace,entry,true);
 const generationStartedMs=options.generation===undefined?undefined:generationStartsV1.get(options.generation)??Date.now();
 if(options.generation!==undefined&&!generationStartsV1.has(options.generation))generationStartsV1.set(options.generation,generationStartedMs!);
 const capture=async(stop:AbortSignal):Promise<SealedCandidateV1>=>{
  const read=()=>captureNxAuthorizerSourcesV1(workspace,entry,stop,{installed:true,...options.workspaceSources===true?{workspaceSources:true}:{},memo:{file:memo}}),captured=await(options.generation===undefined?read():withNxAuthorizerReadSessionV1(options.generation,read)),bytes=nxAuthorizerCapturedBytesV1(captured),imports=nxAuthorizerCapturedImportsV1(workspace,captured),policy=closureSchema.definitions.Policy.const;
  requireNxAuthorizerEntrySitesDeclaredV1(bytes,environment);requireNxAuthorizerWorkerRolesDispatchedV1(bytes,environment);
  const files:SealedCandidateV1["snapshot"]["files"][number][]=[];let total=0;
  for(const row of captured.manifest.sources){
   const value=bytes.get(row.path);
   if(!value||join(workspace,row.path).length>sealedPolicyV1.maximumPathCharacters||value.byteLength>policy.maximumFileBytes)throw Error(sealedTextV1(sealedLanguagesV1(),"compilerImageBounded"));
   total+=value.byteLength;if(total>policy.maximumSourceBytes||files.length>=policy.maximumFiles)throw Error(sealedTextV1(sealedLanguagesV1(),"compilerClosureBounded"));
   files.push(Object.freeze({...row,base64:Buffer.from(value).toString("base64"),imports:imports.get(row.path)!}));
  }
  const stored=await readNxAuthorizerMemoV1(memo);
  return{snapshot:Object.freeze({version:1 as const,root:workspace,entry,files:Object.freeze(files)}),...(stored?{structure:{directories:stored.directories,observations:stored.observations}}:{})};
 };
 return resolveSealedImplementationV1(workspace,store,{capture,loader:buildSourceClosureStreamLoaderV1,environment,...(signal?{signal}:{}),...(options.stage?{stage:true}:{}),...(options.current?{current:true}:{}),...(options.commandStartedMs!==undefined?{commandStartedMs:options.commandStartedMs}:{}),...(options.step?{step:options.step}:{}),...(generationStartedMs!==undefined?{generation:true,generationStartedMs}:{}),write});
}

/** 🧪️ Moves the pointer of a candidate that {@link promoteLiveTreeV1} staged (`stage`), after the suites passed against it; `moved` when a peer promoted meanwhile. */
export const commitStagedLiveTreeV1=(root:string,entry:string,staged:SealedResolutionV1,environment:Readonly<Record<string,string|undefined>>,write:(text:string)=>void,tested:Readonly<Record<string,unknown>>|null):Promise<SealedResolutionV1>=>commitStagedSealedV1(resolve(root),sealedEntryOfV1(resolve(root),entry),staged,{environment,write,tested});

/** 🧹️ Rolls back a staged candidate: the pointer was never moved, the unreferenced snapshot and receipt are removed. */
export const discardStagedLiveTreeV1=(root:string,entry:string,staged:SealedResolutionV1):boolean=>discardStagedSealedV1(sealedEntryOfV1(resolve(root),entry),staged);
