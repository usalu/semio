import {decodeProtobufV1,REAPI_V1,type ProtobufMessageV1} from "../../📡️wire/📦️protobuf/🟦️.ts";
import type {RemoteExecutionContentV1} from "../../🗄️content/🟦️.ts";
import {remoteExecutionDigestV1,type RemoteExecutionDigestV1} from "../../🟦️.ts";

type Wired=Readonly<{hash:string;size_bytes:number|string}>;
type Node=Readonly<{files:readonly {digest:Wired}[];directories:readonly {digest:Wired}[]}>;

/** 🧾️ Whether every blob that a cached action result names (output files, the streams, and the files and directories of its output directories) is still in the content store: an action cache entry outlives evicted blobs, and serving it makes every requester compile the unit itself, forever. Bytes that are no action result are incomplete.
 * @see https://github.com/bazelbuild/remote-apis/blob/main/build/bazel/remote/execution/v2/remote_execution.proto */
export async function cachedResultCompleteV1(content:RemoteExecutionContentV1,instance:string,bytes:Uint8Array,signal:AbortSignal):Promise<boolean>{
 let result:ProtobufMessageV1;
 try{result=decodeProtobufV1(REAPI_V1.actionResult,bytes);}catch{return false;}
 const wanted:RemoteExecutionDigestV1[]=[];
 const want=(digest:Wired|undefined):void=>{if(digest&&Number(digest.size_bytes)>0)wanted.push(remoteExecutionDigestV1(digest.hash,digest.size_bytes));};
 const read=async(digest:Wired):Promise<Uint8Array|undefined>=>Number(digest.size_bytes)===0?new Uint8Array(0):content.read(instance,remoteExecutionDigestV1(digest.hash,digest.size_bytes),signal);
 const walk=async(digest:Wired):Promise<boolean>=>{
  const blob=await read(digest);
  if(!blob)return false;
  const node=decodeProtobufV1(REAPI_V1.directory,blob) as unknown as Node;
  for(const file of node.files)want(file.digest);
  for(const child of node.directories)if(!await walk(child.digest))return false;
  return true;
 };
 for(const file of result.output_files as {digest:Wired}[])want(file.digest);
 if((result.stdout_raw as Uint8Array).length===0)want(result.stdout_digest as Wired|undefined);
 if((result.stderr_raw as Uint8Array).length===0)want(result.stderr_digest as Wired|undefined);
 for(const output of result.output_directories as {root_directory_digest?:Wired;tree_digest?:Wired}[]){
  if(output.root_directory_digest&&!await walk(output.root_directory_digest))return false;
  if(output.tree_digest){
   const blob=await read(output.tree_digest);
   if(!blob)return false;
   const tree=decodeProtobufV1(REAPI_V1.tree,blob) as unknown as {root?:Node;children:readonly Node[]};
   for(const node of [...tree.root?[tree.root]:[],...tree.children])for(const file of node.files)want(file.digest);
  }
 }
 return wanted.length===0||(await content.missing(instance,wanted,signal)).length===0;
}
