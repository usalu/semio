import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";
import{join}from"node:path";
import{brotliCompressSync,brotliDecompressSync}from"node:zlib";
import{GENERATION_POLICY_V1,readGenerationManifestV1,readGenerationPointerV1}from"../../../🟨️.mjs";
import{createEnvPinStoreV1}from"../../📌️env-pins/🟨️.mjs";
import{pinOfManifestV1}from"../../🪞️reader/🟨️.mjs";
import{FLEET_POLICY_V1 as P,treeFingerprintV1}from"../🟨️.mjs";

/** 🗜️ The neutral encoding of a plan graph: its JSON with the checkout root replaced by the root token (`neutralize`, a text rewrite), compressed; `decode` expands the token to this checkout's root (`expand`) and refuses anything that is not a version 1 plan graph document. */
export function createSliceCodecV1({neutralize,expand}){
 return Object.freeze({
  encode:slice=>brotliCompressSync(Buffer.from(neutralize(JSON.stringify({version:1,graph:slice.graph})),"utf8")),
  decode(bytes){
   const document=JSON.parse(expand(brotliDecompressSync(bytes,{maxOutputLength:P.maximumSliceBytes}).toString("utf8")));
   if(document===null||typeof document!=="object"||document.version!==1||document.graph===undefined)throw refuseBuildV1("invalid","graph.plan-graph-document-required");
   return{graph:document.graph};
  },
 });
}

/** 🌳️ The fingerprints of the tree a machine can state from its generation store (`root`, read through `fs`), most specific first: the newest environment pin (environment and observed facts) and the sealed generation (its environment, no facts). A plan graph is looked up under each and published under each, so a machine that only holds a sealed generation (fetched, never read in full) finds what a planner published from its pin. None without either. */
export async function fleetTreesOfStoreV1({fs,root,identity,platform,code,signal}){
 const registry=await identity(),trees=[],state=pin=>trees.push(treeFingerprintV1({identity:registry,platform,code,index:pin.index,facts:pin.facts}));
 const pin=await createEnvPinStoreV1({fs,root:join(root,"owner-pins")}).pin({signal});
 if(pin)state(pin);
 try{
  const pointer=readGenerationPointerV1(await fs.read(join(root,GENERATION_POLICY_V1.pointer))??new Uint8Array()),bytes=pointer.manifest?await fs.read(join(root,GENERATION_POLICY_V1.manifests,pointer.manifest+".json")):undefined,sealed=bytes?pinOfManifestV1(readGenerationManifestV1(bytes)):undefined;
  if(sealed)state(sealed);
 }catch{}
 return[...new Set(trees)];
}

/** 🗺️ Serves the plan graph of a `current` request from the fleet: a machine whose tree fingerprint (`treesOf`) equals the one a planner published for the same arguments, tool and policy takes that graph (never its generation pin, which is local process state) and plans nothing; otherwise it loads the slice as before and publishes the result in the background when it may write. `fresh` requests are never served from the fleet: they ask for the tree as it is now, the fingerprints are those of the last read. `treesOf` answers the fingerprints to look up under and publish under (none: the machine plans alone). `idle()` answers when the background publications ended. */
export function withFleetSliceV1(loadSlice,{exchange,identity,treesOf,codec}){
 const pending=new Set();
 const load=async(control,request)=>{
  if(request.graphPolicy!=="current")return loadSlice(control,request);
  let trees;try{trees=await treesOf({signal:request.signal});}catch{}
  if(!trees?.length)return loadSlice(control,request);
  const registry=await identity(),shape={arguments:request.arguments,tool:request.tool,graphPolicy:request.graphPolicy};
  for(const tree of trees){
   const bytes=await exchange.fetchSlice({identity:registry,tree,request:shape,signal:request.signal});
   if(bytes)try{return Object.freeze({...codec.decode(bytes),stats:{served:"fleet"}});}catch{}
  }
  const slice=await loadSlice(control,request);
  if(exchange.upload){
   const job=(async()=>{try{const bytes=codec.encode(slice);for(const tree of trees)await exchange.publishSlice({identity:registry,tree,request:shape,bytes});}catch{}})().finally(()=>pending.delete(job));
   pending.add(job);
  }
  return slice;
 };
 return Object.assign(load,{idle:async()=>{while(pending.size)await Promise.all([...pending]);}});
}
