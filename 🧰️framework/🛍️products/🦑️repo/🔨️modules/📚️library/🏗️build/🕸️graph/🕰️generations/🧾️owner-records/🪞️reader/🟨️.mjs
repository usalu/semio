import{environmentDigestV1,environmentPartsV1}from"../../🌍️environment/🟨️.mjs";
import{compareCodePointsV1 as cp}from"../../🧮️fact-codec/🟨️.mjs";
import{indexEnvironmentV1}from"../../🧩️environment-components/🟨️.mjs";
import{assembleOwnerViewV1,closureReadyV1,renderOwnerRecordMessageV1}from"../🟨️.mjs";
import{partsOfEnvironmentV1}from"../🌐️part-records/🟨️.mjs";
import{treeFingerprintV1}from"../🛰️fleet-exchange/🟨️.mjs";

/** 📋️ The owner table of the environment a manifest was built under: `[name, root, native root or null]` of its untagged projects, in the order the environment sorts them. */
export const ownerTableOfManifestV1=manifest=>Object.entries(manifest.owners).filter(([,row])=>row.kind==="project"&&!row.tag).map(([name,row])=>[name,row.root,row.nativeRoot??null]);

/** 📌️ The environment a reader pins from a sealed manifest: its stored parts plus the owner table of its rows, accepted only when they digest to the manifest's own environment digest (undefined otherwise, the reader then stays on the sealed generation). */
export function pinOfManifestV1(manifest){
 if(!manifest?.envParts||typeof manifest.env!=="string")return undefined;
 const parts=environmentPartsV1({...manifest.envParts,owners:ownerTableOfManifestV1(manifest)});
 return environmentDigestV1(parts)===manifest.env?Object.freeze({environment:manifest.env,index:indexEnvironmentV1(parts)}):undefined;
}

/** 🧱️ The manifest row of an owner whose newest holding record names another fragment than the base row: the fields of the fragment document, the digest of the record's fragment, the size the port knows (the base row's when it does not), and the digest of the components the record read. */
export const viewRowV1=({fragment,record,bytes})=>Object.freeze({root:fragment.root,kind:fragment.kind,fragment:record.fragment,bytes,targets:fragment.targets,edgesReads:record.readsDigest,...(fragment.config?{config:fragment.config}:{}),...(fragment.nativeRoot?{nativeRoot:fragment.nativeRoot}:{})});

/** 🪞️ The manifest of a view: the base manifest with the rows of the chosen records whose fragment differs and, when the view stands on part records of a newer environment than the sealed one (`parts.sealed` false), the global fragment, fact index, frontier and membership those records name; every other field (membership of the sealed generation, identity) is the base's. The pointer names the view generation next to the base pointer. */
export function composeViewManifestV1({base,view,rows,parts}){
 const owners={...base.manifest.owners},moved=parts&&!parts.sealed?{global:parts.global,factIndex:parts.facts,frontier:parts.frontier,membership:parts.membership}:{};
 for(const[name,row]of rows)owners[name]=row;
 return Object.freeze({pointer:Object.freeze({...base.pointer,view:view.generation}),manifest:Object.freeze({...base.manifest,...moved,owners})});
}

/** 🪞️ Serves `current` reads from published owner records: when every owner of the closure of a command holds a record under the environment pinned from the sealed manifest, the command is answered from those records (a sealed generation that is behind does not make it wait, fail or restart a read); otherwise, and for every other policy, the engine answers as before. the environment pinned is the newest published pin (`deps.pins`, the environment of the newest verifier read, with the facts it observed) when it was derived from the sealed generation or a newer one, else the one of the sealed manifest: a record derived under an older environment is never served when a component its edges read moved, and under a pin with facts never when the facts of its owner moved or were not observed. the global parts (global fragment, fact index, frontier) of the answer are the sealed manifest's only when the pin is the sealed environment, else the newest part records published under the pinned environment (`deps.parts`), and when one of them is missing the engine answers. `deps`: `fleet` (the exchange with the fleet store, optional: parts and owner records this machine lacks are fetched from it before the engine would derive them, only for the owners of the closure that do not hold), `records` (the owner record store), `parts` (the part record store), `pins` (the environment pin store, optional), `implementation` (the reader's implementation id) or `assemble(heads,index,names)`, `say(key,fields)`, `fragmentSize(digest)`, `language`. */
export function withOwnerViewV1(engine,deps){
 const assemble=deps.assemble??((heads,index,names,facts)=>assembleOwnerViewV1({heads,index,implementation:deps.implementation,names,facts}));
 async function serve({request,roots,closure}){
  const{signal,policy="fresh"}=request;
  if(policy!=="current")return undefined;
  const base=await engine.read(signal);
  if(!base?.manifest||base.manifest.identity!==request.identity)return undefined;
  const published=await deps.pins?.pin({signal}),sealed=pinOfManifestV1(base.manifest),pin=published&&published.identity===request.identity&&published.base>=base.manifest.generation?published:sealed;
  if(!pin)return undefined;
  const fleet={owners:0,parts:0},wantedParts=()=>partsOfEnvironmentV1({store:deps.parts,env:pin.environment,manifest:base.manifest,signal});
  let parts=await wantedParts();
  if(!parts.complete&&deps.fleet){
   fleet.parts=(await deps.fleet.fetchParts({identity:request.identity,env:pin.environment,tree:treeFingerprintV1({identity:request.identity,platform:deps.fleet.platform,code:deps.implementation??"",index:pin.index,facts:pin.facts}),parts:deps.parts,signal})).parts;
   parts=await wantedParts();
  }
  if(!parts.complete)return undefined;
  let names;
  try{names=roots===undefined?new Set(Object.keys(base.manifest.owners)):await closure(base);}catch{return undefined;}
  const wanted=[...names].filter(name=>!base.manifest.owners[name]?.tag);
  let{heads}=await deps.records.heads(wanted,{signal}),view=assemble(heads,pin.index,wanted,pin.facts);
  if(!closureReadyV1(view,wanted).ready&&deps.fleet){
   const need=[...view.stale.map(row=>row.name),...view.missing],holds=record=>assemble(new Map([[record.name,[record]]]),pin.index,[record.name],pin.facts).usable===1;
   fleet.owners=(await deps.fleet.fetchOwners({identity:request.identity,names:need,holds,records:deps.records,signal})).fetched;
   if(fleet.owners){heads=new Map([...heads,...(await deps.records.heads(need,{signal})).heads]);view=assemble(heads,pin.index,wanted,pin.facts);}
  }
  if(!closureReadyV1(view,wanted).ready)return undefined;
  const rows=new Map();
  for(const record of view.chosen){
   const row=base.manifest.owners[record.name];
   if(row?.fragment===record.fragment)continue;
   const fragment=await engine.readFragment({fragment:record.fragment});
   if(!fragment)return undefined;
   rows.set(record.name,viewRowV1({fragment,record,bytes:await deps.fragmentSize?.(record.fragment)??row?.bytes??0}));
  }
  deps.say?.("usable",{usable:view.usable,total:view.total,percent:Math.floor(100*view.usable/Math.max(view.total,1)),environment:pin.environment.slice(0,8)});
  return{current:composeViewManifestV1({base,view,rows,parts}),served:"records",built:false,published:false,computed:0,names:new Set(names),view:{usable:view.usable,total:view.total,generation:view.generation},fleet};
 }
 return Object.freeze({...engine,
  async refreshClosure(input){
   const{roots,neighbors,closure,...request}=input,served=await serve({request,roots:roots??[],closure:base=>closure?closure(base,{signal:request.signal}):engine.closureOf(base,roots,{neighbors,signal:request.signal})});
   return served??engine.refreshClosure(input);
  },
  async refresh(request){return await serve({request,roots:undefined})??engine.refresh(request);},
 });
}

/** 💬️ The words of the view coverage of this process. */
export const renderViewCoverageV1=(fields,language)=>renderOwnerRecordMessageV1("usable",fields,language);
