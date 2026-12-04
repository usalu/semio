import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

/** ⚙️ The authored source observation transport limits and executable capability. */
export const SOURCE_DIGEST_WORKER_V1=schema.definitions.Worker.const;
const worker=SOURCE_DIGEST_WORKER_V1;
const invalid="Invalid source observations / Ungültige Quellbeobachtungen";
/** 🔄️ A source changed while its bytes were being observed. */
export class SourceDigestChangedV1 extends Error {
 constructor(){super("Source changed while hashing / Quelle wurde während der Prüfsummenberechnung geändert");this.name="SourceDigestChangedV1";}
}

export type NativeSourceDigestReaderV1=(root:string,paths:readonly string[],signal:AbortSignal)=>Promise<readonly (string|null)[]|undefined>;

/** 🔬️ Borrows the original build scope for bounded physical reads below one explicit child directory. */
export function createNativeSourceDigestReaderV1(executable:string,original:ScriptInvocation,phase:ResourceLeaseControl):NativeSourceDigestReaderV1{
 requireIssuedResourceControlInvocationV1(phase,original);
 return async(root,paths,signal)=>{
  requireIssuedResourceControlInvocationV1(phase,original);
  signal.throwIfAborted();
  if(paths.length===0)return [];
  if(paths.length>worker.maximumFiles)return undefined;
  const portable=paths.map(path=>path.length>256||/[\uD800-\uDFFF]/u.test(path)?"":path);
  const bytes=Buffer.from(JSON.stringify({version:1,paths:portable}));
  if(bytes.length>worker.maximumRequestBytes)return undefined;
  const input:{version:1;base64:string}[]=[];
  for(let offset=0;offset<bytes.length;offset+=worker.chunkBytes)input.push({version:1 as const,base64:bytes.subarray(offset,offset+worker.chunkBytes).toString("base64")});
  const answer=await withRequestedIssuedResourceControlV1(phase,0,async control=>{
   const result=await captureOwnedCommandResultV1(executable,[worker.argument],root,{control,env:{},input,output:{maximumBytes:worker.maximumReplyBytes,maximumLines:1}});
   checkResourceLeaseControl(control);
   if(result.status===worker.unavailable&&result.signal===null)return undefined;
   if(result.status===worker.changed&&result.signal===null)return null;
   if(result.status!==0||result.signal!==null||result.stderr!=="")throw Error(invalid);
   const document=JSON.parse(result.stdout);
   if(document?.version!==1||Object.keys(document).length!==2||!Array.isArray(document.digests)||document.digests.length!==paths.length
     ||document.digests.some((value:unknown)=>value!==null&&(typeof value!=="string"||!/^[a-f0-9]{64}$/u.test(value))))throw Error(invalid);
   return document.digests as (string|null)[];
  },signal);
  if(answer===null)throw new SourceDigestChangedV1();
  return answer;
 };
}
