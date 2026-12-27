import {randomBytes} from "node:crypto";
import {lstat,mkdir,open,readdir,rename,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {acquireResourceLease,checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {retireArtifactDirectoriesV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import type {RepositoryArtifactRequestV1} from "../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/👓️reading/📋️contract/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {componentModelGenerationPathV1,componentModelLayoutV1,componentModelRequestV1,encodeComponentModelHeadV1,readComponentModelHeadV1,readComponentModelIntentV1,type ComponentModelHeadV1,type ComponentModelLayoutV1} from "../📋️contract/🟦️.ts";
const layoutPolicy=schema.definitions.Layout.const;
export type ComponentModelHeadOptionsV1=Readonly<{leaseDirectory:string;signal:AbortSignal;control?:ResourceLeaseControl}>;

/** 🧭️ Reads the head of one plugin without any lease: the head is only ever replaced by an atomic rename, so a read sees a whole old or a whole new document; an absent head is undefined. */
export async function readComponentModelHeadFileV1(head:string,signal?:AbortSignal):Promise<ComponentModelHeadV1|undefined>{
 signal?.throwIfAborted();
 let file:Awaited<ReturnType<typeof open>>;
 try{
  const entry=await lstat(head);
  if(!entry.isFile()||entry.isSymbolicLink()||entry.nlink!==1)throw Error("Physical component model head required");
  file=await open(head,"r");
 }catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
 try{
  const facts=await file.stat();
  if(!facts.isFile()||facts.size<1||facts.size>layoutPolicy.maximumHeadBytes)throw Error("Finite component model head required");
  const bytes=Buffer.alloc(facts.size+1);
  let length=0;
  while(length<bytes.length){
   signal?.throwIfAborted();
   const {bytesRead}=await file.read(bytes,length,bytes.length-length,length);
   if(bytesRead===0)break;
   length+=bytesRead;
  }
  if(length!==facts.size)throw Error("Component model head changed extent");
  return readComponentModelHeadV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes.subarray(0,length))));
 }finally{await file.close();}
}

/** 🔭️ Resolves the generation the head names right now into the exact reader request; the reader then holds a lease on that generation only. */
export async function resolveComponentModelRequestV1(productsRoot:string,value:unknown,signal?:AbortSignal):Promise<RepositoryArtifactRequestV1>{
 const intent=readComponentModelIntentV1(value),head=await readComponentModelHeadFileV1(componentModelLayoutV1(productsRoot,intent).head,signal);if(!head)throw Object.assign(Error("Published component model required: "+intent.pluginId),{code:"ENOENT"});return componentModelRequestV1(productsRoot,intent,head.generation);
}

/** 🔁️ Runs a read against the resolved generation and, when it fails before the consumer started because the generation vanished (a publication retired it between the head read and the lease), re-resolves the head and retries; the consumer itself never runs twice. */
export async function withResolvedComponentModelV1<T>(productsRoot:string,value:unknown,signal:AbortSignal|undefined,read:(request:RepositoryArtifactRequestV1,started:()=>void)=>Promise<T>):Promise<T>{
 const intent=readComponentModelIntentV1(value),layout=componentModelLayoutV1(productsRoot,intent);
 return withResolvedModelGenerationV1(layout,signal,(generation,started)=>read(componentModelRequestV1(productsRoot,intent,generation),started));
}

/** 🪝️ Reopens a moved model head only if the previous immutable generation vanished before borrowing. */
export async function withResolvedModelGenerationV1<T>(layout:ComponentModelLayoutV1,signal:AbortSignal|undefined,read:(generation:string,started:()=>void)=>Promise<T>):Promise<T>{
 for(let attempt=0;;attempt++){
  const head=await readComponentModelHeadFileV1(layout.head,signal);
  if(!head)throw Object.assign(Error("Published model generation required: "+layout.owner),{code:"ENOENT"});
  let entered=false;
  try{return await read(head.generation,()=>{entered=true;});}catch(error){
   if(entered)throw error;
   const moved=(await readComponentModelHeadFileV1(layout.head,signal))?.generation;
   if(attempt>=3||moved===undefined||moved===head.generation)throw error;
  }
 }
}

async function replaceFileV1(source:string,destination:string,signal:AbortSignal):Promise<void>{
 for(let attempt=0;;attempt++){
  try{await rename(source,destination);return;}catch(error){
   if(!["EPERM","EACCES","EBUSY"].includes((error as NodeJS.ErrnoException).code??"")||attempt>=5)throw error;
   await delay(25*2**attempt,undefined,{signal});
  }
 }
}

/** 🖋️ Writes a closed generation head through a platform-safe atomic rename. */
async function writeModelHeadV1(headFile:string,head:ComponentModelHeadV1,signal:AbortSignal):Promise<void>{
 const temporary=headFile+"."+randomBytes(6).toString("hex")+".tmp";
 await mkdir(dirname(temporary),{recursive:true});
 try{await writeFile(temporary,encodeComponentModelHeadV1(head),{flag:"wx",signal});await replaceFileV1(temporary,headFile,signal);}
 catch(error){await rm(temporary,{force:true});throw error;}
}

/** 🚀️ Promotes an immutable generation while retaining the reclamation ledger under one writer lease. */
export async function promoteComponentModelGenerationV1(layout:ComponentModelLayoutV1,generation:string,options:ComponentModelHeadOptionsV1):Promise<Readonly<{head:ComponentModelHeadV1;retired:readonly string[];held:readonly string[]}>>{
 const path=componentModelGenerationPathV1(layout,generation),{signal,control}=options;
 signal.throwIfAborted();if(control)checkResourceLeaseControl(control);
 const lease=await acquireResourceLease({directory:options.leaseDirectory,resource:"artifact:"+layout.head,mode:"exclusive",signal,control,timeoutMs:layoutPolicy.writerTimeoutMilliseconds});
 try{
  const facts=await lstat(path);
  if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Physical immutable model generation required");
  const current=await readComponentModelHeadFileV1(layout.head,signal);
  const previous=[...new Set([...current?.previous??[],...current&&current.generation!==generation?[current.generation]:[]])].filter(row=>row!==generation);
  const published=readComponentModelHeadV1({version:1,generation,previous:previous.slice(-layoutPolicy.maximumPrevious)});
  await writeModelHeadV1(layout.head,published,signal);
  const outcome=await retireArtifactDirectoriesV1(published.previous.map(row=>componentModelGenerationPathV1(layout,row)),{leaseDirectory:options.leaseDirectory,signal,control});
  const present=new Set(await readdir(layout.directory)),owed=published.previous.filter(row=>present.has(row));
  const head=owed.length===published.previous.length?published:readComponentModelHeadV1({version:1,generation,previous:owed});
  if(head!==published)await writeModelHeadV1(layout.head,head,signal);
  return Object.freeze({head,retired:Object.freeze(outcome.retired.map(path=>basename(path))),held:Object.freeze(outcome.held.map(path=>basename(path)))});
 }finally{lease.release();}
}
