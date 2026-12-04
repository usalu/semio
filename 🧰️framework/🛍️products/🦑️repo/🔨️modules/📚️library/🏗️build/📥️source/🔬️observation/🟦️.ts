import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {CheckoutSnapshotFileObservationV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

/** ⚙️ The authored source observation transport limits and executable capability. */
export const SOURCE_DIGEST_WORKER_V1=schema.definitions.Worker.const;
const worker=SOURCE_DIGEST_WORKER_V1;
const version=schema.properties.version.const;
const invalid="Invalid source observations / Ungültige Quellbeobachtungen";
/** 🔄️ A source changed while its bytes were being observed. */
export class SourceDigestChangedV1 extends Error {
 constructor(){super("Source changed while hashing / Quelle wurde während der Prüfsummenberechnung geändert");this.name="SourceDigestChangedV1";}
}

export type NativeSourceDigestReaderV1=(root:string,paths:readonly string[],signal:AbortSignal)=>Promise<readonly (string|null)[]|undefined>;
export type NativeSourceFileReaderV1=(root:string,paths:readonly string[],signal:AbortSignal)=>Promise<readonly (CheckoutSnapshotFileObservationV1|null)[]|undefined>;

/** 🔢️ Reads physical source facts from an executable admitted for this observation contract. */
export function createNativeSourceFileReaderV1(executable:string,original:ScriptInvocation,phase:ResourceLeaseControl):NativeSourceFileReaderV1{
 requireIssuedResourceControlInvocationV1(phase,original);
 return async(root,paths,signal)=>{
  requireIssuedResourceControlInvocationV1(phase,original);
  signal.throwIfAborted();
  if(paths.length>worker.maximumFiles)return undefined;
  const probe=paths.length===0;
  const portable=paths.map(path=>path.length>256||/[\uD800-\uDFFF]/u.test(path)?"":path);
  const bytes=Buffer.from(JSON.stringify({version,paths:portable}));
  if(bytes.length>worker.maximumRequestBytes)return undefined;
  const input:{version:1;base64:string}[]=[];
  for(let offset=0;offset<bytes.length;offset+=worker.chunkBytes)input.push({version:1 as const,base64:bytes.subarray(offset,offset+worker.chunkBytes).toString("base64")});
  const answer=await withRequestedIssuedResourceControlV1(phase,0,async control=>{
   const result=await captureOwnedCommandResultV1(executable,[worker.argument],root,{control,env:{},input,output:{maximumBytes:worker.maximumReplyBytes,maximumLines:1}});
   checkResourceLeaseControl(control);
   if(probe&&(result.status!==0||result.signal!==null||result.stderr!==""))return undefined;
   if(result.status===worker.unavailable&&result.signal===null)return undefined;
   if(result.status===worker.changed&&result.signal===null)return null;
   if(result.status!==0||result.signal!==null||result.stderr!=="")throw Error(invalid);
   let document;
   try{document=JSON.parse(result.stdout);}catch(error){if(probe)return undefined;throw error;}
   if(document?.version!==version||Object.keys(document).length!==2||!Array.isArray(document.files)||document.files.length!==paths.length
     ||document.files.some((value:unknown)=>value!==null&&(!value||typeof value!=="object"||Object.keys(value).length!==2
       ||!("sha256" in value)||typeof value.sha256!=="string"||value.sha256.length!==64||!/^[a-f0-9]{64}$/u.test(value.sha256)
       ||!("executable" in value)||typeof value.executable!=="boolean"))){
    if(probe)return undefined;
    throw Error(invalid);
   }
   return document.files as (CheckoutSnapshotFileObservationV1|null)[];
  },signal);
  if(answer===null)throw new SourceDigestChangedV1();
  return answer;
 };
}

/** 🧰️ Selects physical source observation only after the qualified executable advertises this schema. */
export async function selectNativeSourceFileReaderV1(executable:string,original:ScriptInvocation,phase:ResourceLeaseControl,root:string,signal:AbortSignal):Promise<NativeSourceFileReaderV1|undefined>{
 const read=createNativeSourceFileReaderV1(executable,original,phase);
 return await read(root,[],signal)===undefined?undefined:read;
}

/** 🔬️ Projects SHA-256 from the physical observations of the admitted build executable. */
export function createNativeSourceDigestReaderV1(executable:string,original:ScriptInvocation,phase:ResourceLeaseControl):NativeSourceDigestReaderV1{
 const read=createNativeSourceFileReaderV1(executable,original,phase);
 return async(root,paths,signal)=>{
  if(paths.length===0){requireIssuedResourceControlInvocationV1(phase,original);signal.throwIfAborted();return [];}
  return (await read(root,paths,signal))?.map(value=>value?.sha256??null);
 };
}
