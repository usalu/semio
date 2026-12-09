import {createHash} from "node:crypto";
import {P,aborted} from "../../🧱️guards/🟨️.mjs";

/** 🧾️ Adds finite whole-graph projection rows to the same generation the writer is publishing. */
export async function publishGenerationAssemblyV1({stream,authority,owners,projectFrames,keep,signal}){
 const witness=await authority.registry();
 if(witness===undefined)return;
 const chunks=[],inventories=new Map(),unavailableAssembly=Symbol();let bytes=0;
 const record=row=>{
  const chunk=Buffer.from(JSON.stringify(row)+"\n");
  bytes+=chunk.length;
  if(bytes>P.maximumAssemblyBytes)return false;
  chunks.push(chunk);
  return createHash("sha256").update(chunk).digest("hex");
 };
 const expand=projects=>{
  for(const reference of authority.references(projects)){
   inventories.set(reference.namespace+":"+reference.digest,reference);
   if(inventories.size>P.maximumAssemblyInventories)throw unavailableAssembly;
  }
  return authority.expand(projects);
 };
 try{
  await authority.batches(stream.nodes(),expand,projects=>{
   for(const [name,project] of Object.entries(projects)){
    aborted(signal);
    const offset=bytes;
    const digest=record({kind:"member",name,fragment:owners[name].fragment,project});
    if(!digest)throw unavailableAssembly;
    projectFrames?.member(name,offset,bytes-offset,digest);
   }
  });
 }catch(error){aborted(signal);if(error===unavailableAssembly||error?.code==="closure-missing")return;throw error;}
 const {dependencies,externalNodes,unavailable}=await stream.finish();
 const endOffset=bytes,endDigest=record({kind:"end",dependencies,namedInputs:authority.namedInputs,externalNodes,unavailable});
 if(!endDigest)return;
 aborted(signal);
 const current=await authority.registry();
 if(current?.registry!==witness.registry||current?.registrySource!==witness.registrySource)return;
 const retained=await keep(Buffer.concat(chunks,bytes));
 return{sha256:retained.digest,bytes:retained.bytes,end:{offset:endOffset,length:bytes-endOffset,sha256:endDigest},...witness,...projectFrames?.value?{projectFrames:projectFrames.value}:{},...inventories.size?{inventories:[...inventories.keys()].sort().map(key=>inventories.get(key))}:{}};
}
