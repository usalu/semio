import {createHash} from "node:crypto";
import {join} from "node:path";
import {remoteCacheEffectiveUploadV1} from "../../../../../🌐️remote-cache/🟦️.ts";
import {remoteCacheFetchV1,resolveRemoteCacheV1} from "../../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";
import {httpRemoteExecutionContentV1,type RemoteExecutionContentV1} from "../../../../../🌐️remote-execution/🗄️content/🟦️.ts";
import {REAPI_V1,decodeProtobufV1,encodeProtobufV1} from "../../../../../🌐️remote-execution/📡️wire/📦️protobuf/🟦️.ts";
import type {GenerationFilePortV1} from "../../../🟨️.mjs";
import {transformGenerationDocumentV1} from "../../../🌐️remote-exchange/🧳️portable/🟦️.ts";
import {FLEET_POLICY_V1 as P,createFleetExchangeV1,type FleetBlobV1,type FleetDocumentsV1,type FleetExchangeV1,type FleetMessageKeyV1,type FleetPortV1} from "../🟨️.mjs";

const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🔌️ The fleet store of owner records on the shared content store of the fleet (the protocol the generation exchange and the remote execution use): blobs are content addressed, a head is the action result of its key whose stdout is the note and whose outputs are the blobs it names, so the store refuses a head whose blob is gone.
 * @see https://github.com/bazelbuild/remote-apis/blob/main/build/bazel/remote/execution/v2/remote_execution.proto */
export function fleetPortOfContentV1(content:RemoteExecutionContentV1,instance:string):FleetPortV1{
 return{
  missing:(digests,signal)=>content.missing(instance,digests,signal),
  put:(digest,bytes,signal)=>content.write(instance,digest,bytes,signal),
  get:(digest,signal)=>content.read(instance,digest,signal),
  putHead:(key,note,digests,signal)=>content.writeActionResult(instance,key,encodeProtobufV1(REAPI_V1.actionResult,{output_files:[...new Map(digests.map(digest=>[digest.hash,digest])).values()].map((digest:FleetBlobV1)=>({path:digest.hash,digest:{hash:digest.hash,size_bytes:digest.size}})),stdout_raw:Buffer.from(note)}),signal),
  async getHead(key,signal){
   const bytes=await content.readActionResult(instance,key,signal);if(!bytes)return undefined;
   const raw=decodeProtobufV1(REAPI_V1.actionResult,bytes).stdout_raw as Uint8Array|undefined;
   return raw&&raw.length>0?Buffer.from(raw):undefined;
  },
 };
}

/** 📄️ The documents of one generation store moved between this checkout and the neutral form of the generation exchange: `neutral` reads a stored document (verified against its name) and replaces the root of the checkout by the root token, `install` expands the root token to this checkout and stores the document under the SHA-256 of its new bytes (the name every generation document has). */
export function generationDocumentsV1({root,workspace,fs}:{root:string;workspace:string;fs:GenerationFilePortV1}):FleetDocumentsV1{
 const path=(directory:string,name:string,extension:string)=>join(root,directory,name+extension);
 return{
  async neutral({directory,extension,name},signal){
   signal?.throwIfAborted();
   const bytes=await fs.read(path(directory,name,extension));
   if(!bytes||bytes.length>P.maximumDocumentBytes||sha(bytes)!==name)return undefined;
   const moved=transformGenerationDocumentV1(`${directory}/${name}${extension}`,bytes,workspace,"neutralize");
   return{hash:sha(moved),bytes:moved};
  },
  async install({directory,extension,bytes},signal){
   signal?.throwIfAborted();
   if(bytes.length>P.maximumDocumentBytes)return undefined;
   const moved=transformGenerationDocumentV1(`${directory}/document${extension}`,bytes,workspace,"expand"),name=sha(moved);
   await fs.write(path(directory,name,extension),moved,{ifAbsent:true});
   return name;
  },
 };
}

/** 🌐️ The exchange of owner records of this process: `undefined` while fleet graph exchange is disabled or no remote cache endpoint is configured. It reaches the fleet store the way the generation exchange does (same endpoint, token and timeouts), writes only where the contract allows it, and keeps the heads of one registry identity and one platform apart. */
export function remoteOwnerExchangeV1(input:Readonly<{environment:Readonly<Record<string,string|undefined>>;workspace:string;root:string;fs:GenerationFilePortV1;platform?:string;say?:(key:FleetMessageKeyV1,fields:Readonly<Record<string,string|number>>)=>void;now?:()=>number}>):FleetExchangeV1|undefined{
 if(input.environment.SEMIO_FLEET_GRAPH==="off")return undefined;
 let resolved;try{resolved=resolveRemoteCacheV1(input.environment,{root:input.workspace});}catch{return undefined;}
 if(!resolved)return undefined;
 const contract=resolved.contract,content=httpRemoteExecutionContentV1({endpoint:contract.endpoint,token:resolved.token,fetch:remoteCacheFetchV1(resolved.environment,{root:input.workspace}),timeoutSeconds:contract.timeoutSeconds,retries:contract.retries});
 return createFleetExchangeV1({port:fleetPortOfContentV1(content,contract.instance),documents:generationDocumentsV1({root:input.root,workspace:input.workspace,fs:input.fs}),platform:input.platform??`${process.platform}-${process.arch}`.toLowerCase(),upload:remoteCacheEffectiveUploadV1(contract),...input.say?{say:input.say}:{},...input.now?{now:input.now}:{}});
}
