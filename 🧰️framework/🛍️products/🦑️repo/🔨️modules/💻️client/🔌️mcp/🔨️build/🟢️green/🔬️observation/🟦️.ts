import {lstatSync,realpathSync} from "node:fs";
import {basename,dirname} from "node:path";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🔬️observation/🔣️.json" with {type:"json"};

const {Worker,Capability,Version,Request,Reply}=schema.definitions,worker=Worker.const;

export type GreenFrontendClaimV1=Readonly<{bytes:number;sha256:string}>;
type PriorRelease=Readonly<{executable:string;digest:string;releaseDigest:string}>;
type GreenEvidence=Readonly<{version:1;frontend:Readonly<{byteLength:number;sha256:string}>;matches:readonly boolean[]}>;
export type NativeGreenContractReaderV1=(witnesses:readonly Uint8Array[])=>Promise<GreenEvidence|undefined>;
type Exchange=(executable:string,args:readonly string[],root:string,body?:Uint8Array)=>Promise<unknown>;
type Selection=Readonly<{prior:PriorRelease;qualify:()=>PriorRelease|undefined;binary:string;expected:GreenFrontendClaimV1;signal:AbortSignal}>;

function physical(path:string){
 try{
  const name=realpathSync(path),stat=lstatSync(path,{bigint:true});
  if(stat.isFile()&&!stat.isSymbolicLink())return {name,stat};
 }catch{return;}
}
type Physical=NonNullable<ReturnType<typeof physical>>;
const sameFile=(a:Physical,b:Physical)=>a.name===b.name||(a.stat.dev===b.stat.dev&&a.stat.ino!==0n&&a.stat.ino===b.stat.ino);
const unchanged=(a:Physical,b:Physical|undefined)=>b!==undefined&&a.name===b.name&&a.stat.dev===b.stat.dev&&a.stat.ino===b.stat.ino&&a.stat.size===b.stat.size&&a.stat.mtimeNs===b.stat.mtimeNs&&a.stat.ctimeNs===b.stat.ctimeNs;

/** 🔒️ Qualifies a distinct physical worker, then checks that its probe and evidence came from the same retained files. */
export async function selectNativeGreenContractReaderV1(options:Selection,exchange:Exchange):Promise<NativeGreenContractReaderV1|undefined>{
 const {prior,binary,expected,signal}=options;
 signal.throwIfAborted();
 if(!Number.isSafeInteger(expected.bytes)||expected.bytes<1||!/^[a-f0-9]{64}$/u.test(expected.sha256))return undefined;
 const witness=physical(prior.executable),target=physical(binary);
 if(!witness||!target||prior.digest===expected.sha256||sameFile(witness,target)||dirname(witness.name)===dirname(target.name)||target.stat.size!==BigInt(expected.bytes))return undefined;
 const root=dirname(target.name),frontend=basename(target.name),stillHeld=()=>unchanged(witness,physical(prior.executable))&&unchanged(target,physical(binary));
 if(!Request.properties.frontend.enum.includes(frontend))return undefined;
 const verified=options.qualify();
 signal.throwIfAborted();
 if(!verified||verified.executable!==prior.executable||verified.digest!==prior.digest||verified.releaseDigest!==prior.releaseDigest||!stillHeld())return undefined;
 const capability=await exchange(witness.name,[worker.argument,worker.capabilityArgument],root);
 signal.throwIfAborted();
 if(!capability||!stillHeld()||validateJsonSchemaSubset(Capability,capability,schema).length!==0)return undefined;
 return async witnesses=>{
  signal.throwIfAborted();
  if(!stillHeld()||witnesses.reduce((total,bytes)=>total+bytes.byteLength,0)>worker.maximumWitnessBytes)return undefined;
  const request={version:Version.const,frontend,expected:{byteLength:expected.bytes,sha256:expected.sha256},witnesses:witnesses.map(bytes=>Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("base64"))};
  if(validateJsonSchemaSubset(Request,request,schema).length!==0)return undefined;
  const body=Buffer.from(JSON.stringify(request));
  if(body.length>worker.maximumRequestBytes)return undefined;
  const response=await exchange(witness.name,[worker.argument],root,body);
  signal.throwIfAborted();
  if(!response||!stillHeld()||validateJsonSchemaSubset(Reply,response,schema).length!==0)return undefined;
  const evidence=response as GreenEvidence;
  if(evidence.frontend.byteLength!==expected.bytes||evidence.frontend.sha256!==expected.sha256||evidence.matches.length!==witnesses.length)return undefined;
  return evidence;
 };
}

/** 🧰️ Uses only the original admitted invocation to probe and run the verified independent program. */
export async function selectOwnedNativeGreenContractReaderV1(options:Selection,invocation:ScriptInvocation,phase:ResourceLeaseControl):Promise<NativeGreenContractReaderV1|undefined>{
 requireIssuedResourceControlInvocationV1(phase,invocation);
 return selectNativeGreenContractReaderV1(options,async(executable,args,root,body)=>{
  const input:{version:1;base64:string}[]=[];
  if(body)for(let offset=0;offset<body.length;offset+=worker.chunkBytes)input.push({version:1,base64:Buffer.from(body.subarray(offset,offset+worker.chunkBytes)).toString("base64")});
  try{
   return await withRequestedIssuedResourceControlV1(phase,0,async control=>{
    const result=await captureOwnedCommandResultV1(executable,args,root,{control,env:{},input,output:{maximumBytes:worker.maximumReplyBytes,maximumLines:1}});
    checkResourceLeaseControl(control);
    if(result.status!==0||result.signal!==null||result.stderr!=="")return undefined;
    try{return JSON.parse(result.stdout) as unknown;}catch{return undefined;}
   },options.signal);
  }catch{
   checkResourceLeaseControl(phase);
   options.signal.throwIfAborted();
   return undefined;
  }
 });
}
