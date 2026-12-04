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
  return true;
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
    if(!record({kind:"member",name,fragment:owners[name].fragment,project}))throw unavailableAssembly;
    projectFrames?.member(name,offset,bytes-offset);
   }
  });
 }catch(error){aborted(signal);if(error===unavailableAssembly||error?.code==="closure-missing")return;throw error;}
 const {dependencies,externalNodes,unavailable}=await stream.finish();
 if(!record({kind:"end",dependencies,namedInputs:authority.namedInputs,externalNodes,unavailable}))return;
 aborted(signal);
 const current=await authority.registry();
 if(current?.registry!==witness.registry||current?.registrySource!==witness.registrySource)return;
 const retained=await keep(Buffer.concat(chunks,bytes));
 return{sha256:retained.digest,bytes:retained.bytes,...witness,...projectFrames?.value?{projectFrames:projectFrames.value}:{},...inventories.size?{inventories:[...inventories.keys()].sort().map(key=>inventories.get(key))}:{}};
}
