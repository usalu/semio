import contract from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {resolveTestFilesV1,testFileCountsV1,validateTestFileDocumentV1,type TestFileResultV1} from "../🟦️.ts";
import {observeProcessLinesV1} from "../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {checkoutOutputReaderV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../⏱️profile/🟨️.mjs";

const protocol=contract.definitions.Protocol.const;

function retained(requested:readonly string[],result:unknown):boolean{
 if(validateTestFileDocumentV1("Result",result).length)return false;
 const receipt=result as TestFileResultV1,files=new Set(requested),received=new Set(receipt.files.map(row=>row.file));
 const identities=new Set(receipt.files.map(row=>JSON.stringify([row.file,row.mode,row.table,row.suite]))),counts=testFileCountsV1(receipt.files);
 return receipt.status==="passed"&&files.size>0&&received.size===files.size&&[...files].every(file=>received.has(file))
  &&identities.size===receipt.files.length&&Object.keys(counts).every(key=>counts[key as keyof typeof counts]===receipt.counts[key as keyof typeof counts])
  &&receipt.files.every(row=>row.status==="passed"&&!row.unverified?.length);
}

/** 🧾️ Checks the human result against existing checkout authority and the admitted remote terminal. */
export async function verifyFleetTestReceiptV1(root:string,paths:unknown,result:unknown,environment:NodeJS.ProcessEnv,signal:AbortSignal):Promise<boolean>{
 if(signal.aborted||!Array.isArray(paths)||!paths.every(path=>typeof path==="string"))return false;
 let requested:readonly string[];
 try{requested=resolveTestFilesV1(root,root,paths);}catch{return false;}
 const reader=checkoutOutputReaderV1(environment);
 if(reader&&requested.length<=contract.definitions.Request.properties.requested.maxItems){
  const input=JSON.stringify({version:protocol.version,schema,requested,result});
  if(Buffer.byteLength(input)<=protocol.maximumBytes){
   const stopped=new AbortController(),control=AbortSignal.any([signal,stopped.signal,AbortSignal.timeout(protocol.timeoutMilliseconds)]);
   let response:unknown;
   const code=await profilePhaseV1("tool.fleet.test-receipt.native",()=>observeProcessLinesV1(reader,[protocol.argument],control,line=>{
    try{response=JSON.parse(line);}catch{stopped.abort();}
   },input,{maximumLineBytes:protocol.maximumResponseBytes,maximumLines:1})).catch(()=>null);
   if(signal.aborted)return false;
   if(code===0&&!stopped.signal.aborted&&response!==null&&typeof response==="object"&&!Array.isArray(response)){
    const row=response as Record<string,unknown>;
    if(Object.keys(row).length===2&&row.version===protocol.version&&typeof row.verified==="boolean"){
     profileMarkV1("tool.fleet.test-receipt.native.served");
     return row.verified;
    }
   }
  }
 }
 return !signal.aborted&&retained(requested,result);
}
