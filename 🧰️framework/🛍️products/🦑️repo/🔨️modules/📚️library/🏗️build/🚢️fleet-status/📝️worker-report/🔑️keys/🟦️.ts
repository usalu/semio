import {readNativeFleetV1} from "../../📥️readers/🦀️native/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import sampleSchema from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json" with {type:"json"};
import {readKeyComparisonV1,type KeyComparisonV1,type KeySamplesRefV1} from "../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts";
import {profileMarkV1} from "../../../⏱️profile/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const policy=schema.definitions.NativeKeySamplePolicy.const,samplePolicy=sampleSchema.definitions.KeySampleReadPolicy.const;
const validate=compileJsonSchemaSubset(schema.definitions.NativeKeySampleFrame,schema);
const encoder=new TextEncoder();

function length(size:number):Uint8Array{
 const word=new Uint8Array(4);
 new DataView(word.buffer).setUint32(0,size);
 return word;
}

/** 🔑️ Lets the owned Rust report worker verify raw bytes returned by the existing signed cache transport. */
export async function readNativeKeyComparisonV1(input:Readonly<{executable:string;root:string;nowMs:number;signal:AbortSignal;adaptive?:boolean}>,refs:Readonly<Record<string,KeySamplesRefV1>>,get:(blob:string)=>Promise<Uint8Array|undefined>):Promise<KeyComparisonV1|undefined>{
 const rows=Object.entries(refs).map(([origin,{blob}])=>({origin,blob}));
 const blobs=[...new Set(rows.map(({blob})=>blob))];
 if(blobs.length===0||input.signal.aborted)return undefined;
 if(input.adaptive&&blobs.length<policy.minimumNativeBlobs)return readKeyComparisonV1(refs,get);
 const header=encoder.encode(JSON.stringify({version:1,refs:rows}));
 if(blobs.length>policy.maximumBlobs||rows.length>schema.definitions.NativeKeySampleRequest.properties.refs.maxItems||header.length>policy.maximumHeaderBytes)return readKeyComparisonV1(refs,get);
 const retained=new Map<string,Promise<Uint8Array|undefined>>();
 const load=(blob:string)=>{
  let result=retained.get(blob);
  if(result===undefined){result=Promise.resolve().then(()=>get(blob)).catch(()=>undefined);retained.set(blob,result);}
  return result;
 };
 type Body=readonly [string,Uint8Array];
 async function* received():AsyncGenerator<Body>{
  const pending=new Map<string,Promise<readonly [string,Uint8Array|undefined]>>();
  let next=0;
  const start=()=>{
   if(next===blobs.length||input.signal.aborted)return;
   const blob=blobs[next++]!;
   pending.set(blob,load(blob).then(bytes=>[blob,bytes] as const));
  };
  for(let index=0;index<samplePolicy.parallelBlobs;index++)start();
  while(pending.size>0){
   input.signal.throwIfAborted();
   const [blob,bytes]=await Promise.race(pending.values());
   pending.delete(blob);
   start();
   if(bytes!==undefined&&bytes.length>0&&bytes.length<=samplePolicy.maximumBytes)yield [blob,bytes];
  }
 }
 const bodies=received();
 const staged:Body[]=[];
 if(input.adaptive){
  let bytes=0;
  while(staged.length<policy.minimumNativeBlobs||bytes<policy.minimumNativeBytes){
   if(input.signal.aborted){void bodies.return(undefined);return undefined;}
   const next=await bodies.next().catch(()=>({done:true} as const));
   if(next.done)return input.signal.aborted?undefined:readKeyComparisonV1(refs,load);
   bytes+=next.value[1].byteLength;
   staged.push(next.value);
  }
 }
 async function* selected(){
  yield* staged;
  yield* bodies;
 }
 async function* frames(){
  yield length(header.length);
  yield header;
  for await(const [blob,bytes] of selected()){
   input.signal.throwIfAborted();
   yield length(bytes.length);
   yield encoder.encode(blob);
   yield bytes;
  }
  input.signal.throwIfAborted();
  yield length(0);
 }
 let comparison:KeyComparisonV1|null|undefined;
 try{
  const accepted=await readNativeFleetV1<{type:"keys";comparison:KeyComparisonV1|null}>({section:"key-samples",executable:input.executable,store:input.root,nowMs:input.nowMs,signal:input.signal,input:frames(),validate:value=>validate.validate(value).length===0},message=>{
   if(comparison!==undefined)throw refuseBuildV1("invalid","fleet-status.duplicate-native-key-comparison");
   comparison=message.comparison;
  });
  if(accepted&&comparison!==undefined){
   profileMarkV1("tool.fleet.fleet.native-keys.accepted",String(comparison?.origins??0));
   return comparison??undefined;
  }
 }catch{}
 finally{void bodies.return(undefined);}
 return input.signal.aborted?undefined:readKeyComparisonV1(refs,load);
}
