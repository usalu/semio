import{createHash}from"node:crypto";
import{join,resolve}from"node:path";
import{Worker}from"node:worker_threads";
import{manifestClosureV1}from"../../../../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts";
import{checkoutTestWorkspaceIsV1}from"../../../🔬️checkout-test/📐️policy/🟦️.ts";
import{remoteClosureRecalledV1,remoteClosureRememberV1,type RemoteClosureEntryV1}from"./📼️record/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,type RemoteClosureGroupV1,type RemoteClosureV1}from"../../📐️policy/🟦️.ts";

const sha=(value:string)=>createHash("sha256").update(value).digest("hex");
const order=(left:string,right:string)=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const closure=policy.pins.closure;

/** 📌️ Whether the request of this operation carries the closure digest of its workspace (`pins.closure.operations` of the policy).
 * @see ../../🧬️schema/🔣️.json `Policy.pins.closure` */
export const remoteClosureWantedV1=(operation:string):boolean=>(closure.operations as readonly string[]).includes(operation);

const lineOf=(row:RemoteClosureEntryV1)=>row.path+"\0"+(row.digest??closure.absent)+"\n";
const sorted=(entries:readonly RemoteClosureEntryV1[])=>[...entries].sort((left,right)=>order(left.path,right.path));

export type{RemoteClosureEntryV1};
/** 🧮️ The closure of the entries cut into the runs that start at `starts` (paths in byte order): every entry is the line `path NUL digest LF` (`-` for an absent file), the entries in byte order of the path; an entry belongs to the last run whose start is not after its path (before the first start: the first run); a run is `from` (its start), the number of its lines and the sha256 of its lines; the digest is sha256 over the run lines `from NUL files NUL sha256 LF`. Pure.
 * @see ../../🧪️tests/🧮️closure/closure.py */
export function remoteClosureWithStartsV1(workspace:string,entries:readonly RemoteClosureEntryV1[],starts:readonly string[]):RemoteClosureV1{
 const rows=sorted(entries),lines=starts.map(()=>[] as string[]);
 let run=0;
 for(const row of rows){while(run+1<starts.length&&order(starts[run+1]!,row.path)<=0)run++;lines[run]?.push(lineOf(row));}
 const groups:RemoteClosureGroupV1[]=starts.map((from,at)=>({from,files:lines[at]!.length,sha256:sha(lines[at]!.join(""))}));
 return{workspace,files:rows.length,digest:sha(groups.map(group=>`${group.from}\0${group.files}\0${group.sha256}\n`).join("")),groups};
}

/** 🧮️ The closure digest of the entries as the requester states it: at most `pins.closure.maximumGroups` runs of `ceil(entries / maximumGroups)` consecutive entries in byte order, the first path of each run as its start. Pure.
 * @see ../../🧪️tests/🧮️closure/closure.py */
export function remoteClosureOfEntriesV1(workspace:string,entries:readonly RemoteClosureEntryV1[]):RemoteClosureV1{
 const rows=sorted(entries),size=Math.max(1,Math.ceil(rows.length/closure.maximumGroups));
 return remoteClosureWithStartsV1(workspace,rows,rows.filter((_,at)=>at%size===0).map(row=>row.path));
}

/** 🔎️ The runs in which two closures over the same starts differ (another number of lines or another digest), in order, at most `limit`, each as its number, the first path of the run (non-ASCII characters as `\u{hex}`, the fault line is plain text) and both counts; empty when the closures are equal. Pure.
 * @see ../../🧪️tests/🧮️closure/closure.py */
export function remoteClosureDifferencesV1(want:RemoteClosureV1,have:RemoteClosureV1,limit:number=closure.maximumDetail):readonly string[]{
 const result:string[]=[];
 for(const [at,group] of want.groups.entries()){
  const other=have.groups[at];
  if(other?.sha256!==group.sha256||other?.files!==group.files)result.push(`run ${at+1}/${want.groups.length} from ${group.from.replace(/[^\x20-\x7e]/gu,char=>`\\u{${char.codePointAt(0)!.toString(16)}}`)} (requester ${group.files} files, here ${other?.files??0})`);
  if(result.length>=limit)break;
 }
 return result;
}

/** 🧠️ The manifests the closure of `workspace` (a checkout relative directory) rests on, with their digests as this checkout holds them now: the recorded answer while it still holds ({@link remoteClosureRecalledV1}), else the manifest closure of the repository (`scope: workspace`, tests of every crate) recorded afterwards. Synchronous and CPU bound on a cold record: run it through {@link remoteClosureComputeV1} where the event loop must stay free.
 * @see ../../../../../../⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts */
export function remoteClosureEntriesOfV1(root:string,workspace:string,directory:string):readonly RemoteClosureEntryV1[]{
 const recalled=remoteClosureRecalledV1(root,workspace,directory);
 if(recalled!==undefined)return recalled;
 const started=Date.now(),inputs=manifestClosureV1(resolve(root),[workspace],{scope:"workspace",tests:"all"}).inputs.map(row=>({path:row.path,digest:row.digest}));
 remoteClosureRememberV1(root,workspace,directory,inputs,started);
 return inputs.filter(row=>!row.path.startsWith(closure.listing));
}

/** 📌️ The checkout relative workspace directory a closure-pinned operation names (`args.workspace`), `undefined` for an operation without closure pin or an argument that is no checkout path. */
export function remoteClosureWorkspaceV1(operation:string,args:Readonly<Record<string,unknown>>):string|undefined{
 if(!remoteClosureWantedV1(operation))return undefined;
 const named=[args.workspace].flat().filter((value):value is string=>typeof value==="string"),workspace=named[0]?.replace(/\/+$/u,"");
 return named.length===1&&workspace!==undefined&&checkoutTestWorkspaceIsV1(workspace)?workspace:undefined;
}

/** 📌️ The closure digest of the workspace of a request, derived synchronously (see {@link remoteClosureEntriesOfV1}); `undefined` when the operation carries none or the closure cannot be derived (the worker then decides alone); never throws.
 * @see ../../🧬️schema/🔣️.json `Request.closure` */
export function remoteClosureOfV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,directory:string):RemoteClosureV1|undefined{
 const workspace=remoteClosureWorkspaceV1(operation,args);
 if(workspace===undefined)return undefined;
 try{const entries=remoteClosureEntriesOfV1(root,workspace,directory);return entries.length===0?undefined:remoteClosureOfEntriesV1(workspace,entries);}catch{return undefined;}
}

/** 📌️ The same as {@link remoteClosureOfV1} with the derivation in a worker thread; never throws except when `signal` aborts. */
export async function remoteClosureOfAsyncV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,directory:string,signal?:AbortSignal):Promise<RemoteClosureV1|undefined>{
 const workspace=remoteClosureWorkspaceV1(operation,args);
 if(workspace===undefined)return undefined;
 try{const entries=await remoteClosureComputeV1(root,workspace,directory,signal);return entries.length===0?undefined:remoteClosureOfEntriesV1(workspace,entries);}catch(error){signal?.throwIfAborted();return undefined;}
}

/** 🧵️ The entries of a workspace closure computed in a worker thread, so a cold derivation (seconds on a large workspace) never blocks the event loop of a worker daemon; ends and terminates the thread when `signal` aborts.
 * @see ./🧵️.ts */
export async function remoteClosureComputeV1(root:string,workspace:string,directory:string,signal?:AbortSignal,entry:string=join(import.meta.dir,"🧵️.ts")):Promise<readonly RemoteClosureEntryV1[]>{
 signal?.throwIfAborted();
 const thread=new Worker(entry,{workerData:{root,workspace,directory}});
 return await new Promise((done,fail)=>{
  const abort=()=>{void thread.terminate();fail(signal?.reason);};
  signal?.addEventListener("abort",abort,{once:true});
  thread.once("message",(message:{entries?:RemoteClosureEntryV1[];error?:string})=>{signal?.removeEventListener("abort",abort);void thread.terminate();if(message.entries)done(message.entries);else fail(Error(message.error??"closure"));});
  thread.once("error",error=>{signal?.removeEventListener("abort",abort);fail(error);});
 });
}
