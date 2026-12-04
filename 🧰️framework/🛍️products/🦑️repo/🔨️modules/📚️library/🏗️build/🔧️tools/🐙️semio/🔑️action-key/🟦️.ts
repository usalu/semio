import {readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1,withOwnedCommandChannelV1,writeOwnedCommandChannelV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {advanceScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {projectionExecutableV1} from "../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts";
import {semioActionKeyV1,semioCanonicalV1,type SemioActionPartsV1} from "../🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

const policy=schema.definitions.Port.const;
const invalid="Invalid Semio action key exchange / Ungültiger Semio-Aktionsschlüsselaustausch";
export type SemioActionKeyPortV1=(parts:SemioActionPartsV1,signal:AbortSignal)=>Promise<string>|string;

/** 📨️ Binds one finite key channel to the original build and drains it after its scheduler. */
export async function withNativeSemioActionKeysV1<T>(root:string,original:ScriptInvocation,control:ResourceLeaseControl,body:(key:SemioActionKeyPortV1)=>Promise<T>):Promise<T>{
 if(process.env[policy.environment]!=="1")return body(semioActionKeyV1);
 const executable=await projectionExecutableV1(root);
 if(!executable)return body(semioActionKeyV1);
 requireIssuedResourceControlInvocationV1(control,original);
 if(checkResourceLeaseControl(control)===null)return body(semioActionKeyV1);
 const ready=Promise.withResolvers<SemioActionKeyPortV1>(),settled=Promise.withResolvers<void>();
 const start=()=>withOwnedCommandChannelV1(executable,[policy.argument],root,{control,env:{},output:{maximumBytes:128*(policy.maximumFrames+1),maximumLines:policy.maximumFrames+1}},async channel=>{
  if(await readOwnedCommandChannelLineV1(channel)!==policy.ready)throw Error(invalid);
  let pending:Promise<void>=Promise.resolve(),frames=0,announced=false;
  const send=async(bytes:Buffer)=>{
   for(let offset=0;offset<bytes.length;offset+=policy.chunkBytes)await writeOwnedCommandChannelV1(channel,{version:1,base64:bytes.subarray(offset,offset+policy.chunkBytes).toString("base64")});
  };
  const key:SemioActionKeyPortV1=(parts,signal)=>{
   const job=pending.then(async()=>{
    signal.throwIfAborted();
    if(frames===policy.maximumFrames)return semioActionKeyV1(parts);
    const request=JSON.stringify({...parts,version:1,kind:"key",execution:semioCanonicalV1(parts.execution),outputs:semioCanonicalV1(parts.outputs)})+"\n";
    const bytes=Buffer.from(request),chunks=Math.ceil(bytes.length/policy.chunkBytes);
    if(bytes.length>policy.maximumRequestBytes||frames+chunks>policy.maximumFrames||/\\u[dD][89a-fA-F][0-9a-fA-F]{2}/u.test(request))return semioActionKeyV1(parts);
    frames+=chunks;
    await send(bytes);
    const line=await readOwnedCommandChannelLineV1(channel);
    const response=line===null?null:JSON.parse(line);
    if(response?.version!==1||typeof response.key!=="string"||!/^[0-9a-f]{64}$/u.test(response.key)||Object.keys(response).length!==2)throw Error(invalid);
    signal.throwIfAborted();
    if(!announced){await advanceScriptInvocation(original,"build:semio:native-action-key","running");announced=true;}
    return response.key as string;
   });
   pending=job.then(()=>undefined,()=>undefined);
   return job;
  };
  ready.resolve(key);
  await settled.promise;
  await pending;
  await send(Buffer.from('{"version":1,"kind":"finish"}\n'));
  const terminal=await readOwnedCommandChannelTerminalV1(channel);
  if(terminal.status!==0||terminal.signal!==null)throw Error(invalid);
 }).then(result=>{
  if(result.capture.status!==0||result.capture.signal!==null||result.capture.stderr!=="")throw Error(invalid);
  requireIssuedResourceControlInvocationV1(control,original);
 });
 let session:Promise<void>|undefined;
 try{
  return await body((parts,signal)=>{
   signal.throwIfAborted();
   if(!session){session=start();void session.catch(ready.reject);}
   return ready.promise.then(key=>key(parts,signal));
  });
 }finally{settled.resolve();await session;}
}
