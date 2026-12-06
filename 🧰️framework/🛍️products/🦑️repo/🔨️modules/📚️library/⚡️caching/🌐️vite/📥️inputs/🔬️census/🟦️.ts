import {createHash} from "node:crypto";
import {lstat,readFile} from "node:fs/promises";
import {join,relative,sep} from "node:path";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {RepositoryCacheStoreV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import type {RepositoryArtifactRequestV1} from "../../../📦️artifacts/👓️reading/🟦️.ts";
import {withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1} from "../../../📦️artifacts/👓️reading/📚️group/🟦️.ts";
import {refuseCachingV1,sayCachingV1} from "../../../📖️texts/🟦️.ts";
import {readViteArtifactInputsV1} from "../🟦️.ts";
const manifestFile=".semio-artifact.json";

/** 🏷️ One readiness verdict of a managed input: `ready` passed the real owner and receipt validation, `missing` has no directory or manifest, `rejected` has a publication the reader refuses. */
export type ViteInputStateV1="ready"|"missing"|"rejected";

/** 🧾️ One managed input of the roster: its store-relative path, its exact owner, the producer target that publishes it, and the digest of its validated output files.
 * @see ./🧬️schema/🔣️.json */
export type ViteInputRowV1=Readonly<{path:string;owner:string;state:ViteInputStateV1;producer:string|null;outputDigest:string|null;reason:string|null}>;

/** 🏭️ Names the normal producer target that publishes the input at one absolute path. */
export type ViteInputProducerV1=Readonly<{path:string;target:string}>;

/** ▶️ Runs the named producer targets under the admitted invocation and settles when they have finished. */
export type ViteInputProducePortV1=(targets:readonly string[],control:ResourceLeaseControl)=>Promise<void>;

/** 📥️ Carries the roster, its producers and the actual issued authority of one startup. */
export type ViteInputPreflightV1=Readonly<{workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl;requests:readonly RepositoryArtifactRequestV1[];producers:readonly ViteInputProducerV1[];produce?:ViteInputProducePortV1}>;

const absent=(error:unknown):boolean=>["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException|null)?.code??"");
const present=(path:string):Promise<boolean>=>lstat(path).then(()=>true,error=>{if(absent(error))return false;throw error;});
const digest=(files:Readonly<Record<string,string>>|undefined):string=>createHash("sha256").update(Object.keys(files??{}).sort().map(name=>name+"\0"+files![name]+"\n").join("")).digest("hex");

const declaredOwner=async(path:string):Promise<string|null>=>{
 const facts=await lstat(path);
 if(!facts.isFile()||facts.size>1048576)return null;
 try{const owner=(JSON.parse(await readFile(path,"utf8")) as {owner?:unknown}).owner;return typeof owner==="string"?owner:null;}catch{return null;}
};

async function memberV1(options:ViteInputPreflightV1,store:RepositoryCacheStoreV1,phase:ResourceLeaseControl,request:RepositoryArtifactRequestV1,target:string|undefined):Promise<ViteInputRowV1>{
 const base={path:relative(store.root,request.path).split(sep).join("/"),owner:request.owner,producer:target??null},row=(state:ViteInputStateV1,outputDigest:string|null,reason:string|null):ViteInputRowV1=>Object.freeze({...base,state,outputDigest,reason});
 requireNativeStoragePathV1(store.root,request.path);
 if(!await present(request.path))return row("missing",null,"directory-absent");
 if(!await present(join(request.path,manifestFile)))return row("missing",null,"manifest-absent");
 const declared=await declaredOwner(join(request.path,manifestFile));
 if(declared!==request.owner)return row("rejected",null,`manifest owner ${declared??"-"} is not ${request.owner}`);
 try{
  const outputDigest=await withRepositoryArtifactGroupV1({workspace:options.workspace,invocation:options.invocation,storage:store.storage,control:store.control,phaseControl:phase,requests:[request],retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,options.invocation,async artifact=>digest(artifact.artifacts[0]?.fileDigests)));
  return row("ready",outputDigest,null);
 }catch(error){phase.signal.throwIfAborted();checkResourceLeaseControl(phase);return row("rejected",null,error instanceof Error?error.message:String(error));}
}

/** 🔬️ Validates every input of the roster through the real group reader, one member at a time, so that one pass reports all of them; a cancelled or released phase aborts instead of being reported as a rejection.
 * @see withRepositoryArtifactGroupV1 */
export function censusViteArtifactInputsV1(options:ViteInputPreflightV1):Promise<readonly ViteInputRowV1[]>{
 const requests=readViteArtifactInputsV1(options.requests),targets=new Map(options.producers.map(row=>[row.path,row.target]));
 return withRepositoryCacheStoreV1(options.workspace,"products",options.invocation,options.control,async(store,phase)=>{
  const rows:ViteInputRowV1[]=[];
  for(const request of requests){phase.signal.throwIfAborted();checkResourceLeaseControl(phase);rows.push(await memberV1(options,store,phase,request,targets.get(request.path)));}
  return Object.freeze(rows);
 });
}

function refusalDataV1(rows:readonly ViteInputRowV1[]){
 const pending=rows.filter(row=>row.state!=="ready"),targets=[...new Set(pending.flatMap(row=>row.producer===null?[]:[row.producer]))].sort();
 return {count:pending.length,total:rows.length,rows:pending.map(row=>`${row.path} [${row.state}${row.reason===null?"":": "+row.reason}] owner ${row.owner}`).join("\n"),targets:targets.length?targets.join(", "):"-"};
}

/** 🚦️ Computes the whole roster once, reports every missing input in a single typed bilingual refusal, schedules the normal producers of the missing ones before the server starts, and proves the roster again afterwards; a clean roster passes without effects.
 * @see censusViteArtifactInputsV1 */
export async function preflightViteArtifactInputsV1(options:ViteInputPreflightV1):Promise<readonly ViteInputRowV1[]>{
 const first=await censusViteArtifactInputsV1(options),pending=first.filter(row=>row.state!=="ready");
 if(!pending.length)return first;
 const targets=[...new Set(pending.flatMap(row=>row.producer===null?[]:[row.producer]))].sort();
 if(!options.produce||!targets.length)throw refuseCachingV1("missing","vite.inputs-incomplete",refusalDataV1(first));
 sayCachingV1("vite.inputs-producing",{count:pending.length,targets:targets.join(", ")});
 options.control.signal.throwIfAborted();
 await options.produce(targets,options.control);
 const second=await censusViteArtifactInputsV1(options);
 if(second.some(row=>row.state!=="ready"))throw refuseCachingV1("missing","vite.inputs-produced-incomplete",refusalDataV1(second));
 return second;
}
