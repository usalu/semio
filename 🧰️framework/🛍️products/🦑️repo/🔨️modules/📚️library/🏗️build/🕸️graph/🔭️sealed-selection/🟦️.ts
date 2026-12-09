import {createHash} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔭️ Why a bounded sealed read handed the request back. */
export type SealedSelectionRefusalV1=keyof typeof schema.texts;
/** 🔭️ The part of a selected graph the verification looks at. */
export type SealedSelectionGraphV1=Readonly<{projects:Readonly<Record<string,Readonly<{root?:string}>>>;admission?:Readonly<{selection?:unknown}>}>;
/** 🔭️ One owner of the registry; only its identity and place take part in the verification. */
export type SealedSelectionOwnerV1=Readonly<{name:string;root:string;manifest?:string}>;
/** 🔭️ What the bounded read needs from the host: the registry, a second reading of it, the one load of the closure from the newest sealed generation and the task prerequisites of a mode. */
export type SealedSelectionRequestV1<G extends SealedSelectionGraphV1>=Readonly<{
  selection:unknown;
  roots:readonly string[];
  registry:Readonly<{owners:readonly SealedSelectionOwnerV1[]}>;
  registryAgain():Promise<Readonly<{owners:readonly SealedSelectionOwnerV1[]}>>;
  load():Promise<G>;
  prerequisites(graph:G,mode:"prototype"|"release"):Promise<readonly string[]>;
  signal?:AbortSignal;
}>;
/** 🔭️ A scoped graph the sealed generation proved, or the reason the ordinary path must run. */
export type SealedSelectionAnswerV1<G>=Readonly<{kind:"served";graph:G;prerequisites:number}>|Readonly<{kind:"refused";reason:SealedSelectionRefusalV1}>;

const flat=(root:string)=>root==="."?"":root;
const canonical=(value:unknown):string=>JSON.stringify(value,(_key,item)=>item!==null&&typeof item==="object"&&!Array.isArray(item)?Object.fromEntries(Object.entries(item).sort(([a],[b])=>a<b?-1:a>b?1:0)):item);
const registryDigest=(owners:readonly SealedSelectionOwnerV1[])=>createHash("sha256").update(canonical([...owners].map(owner=>[owner.name,flat(owner.root),owner.manifest??""]).sort((a,b)=>a[0]!<b[0]!?-1:a[0]!>b[0]!?1:0))).digest("hex");
const aborted=(error:unknown,signal?:AbortSignal)=>signal?.aborted===true||error!==null&&typeof error==="object"&&"name"in error&&schema.abortNames.includes(String(error.name));
const refusalOf=(error:unknown):SealedSelectionRefusalV1|undefined=>{
  const code=error!==null&&typeof error==="object"&&"code"in error?String(error.code):undefined;
  if(code===undefined)return undefined;
  for(const [reason,codes] of Object.entries(schema.codes))if(codes.includes(code))return reason as SealedSelectionRefusalV1;
  return undefined;
};

/** 🔭️ The text of a refusal in one language. */
export function sealedSelectionTextV1(reason:SealedSelectionRefusalV1,language:"en"|"de"):string{return schema.texts[reason][language];}

/** 🔭️ Reads a selected scope from the newest sealed generation without a graph writer: the closure is loaded once from one manifest, then the selection, the places of the selected projects and a second reading of the owner registry are verified against the request and the task prerequisites of both compiler modes are walked over the loaded closure. A cancellation propagates, every other failure of a sealed generation (nothing sealed, retired fragments, an unknown project) and every failed check is a refusal that costs the ordinary path nothing; a fault that is no refusal propagates.
 * @see ./🧪️tests/🟦️.ts */
export async function readSealedSelectionV1<G extends SealedSelectionGraphV1>(request:SealedSelectionRequestV1<G>):Promise<SealedSelectionAnswerV1<G>>{
  const {signal}=request,refuse=(reason:SealedSelectionRefusalV1):SealedSelectionAnswerV1<G>=>({kind:"refused",reason});
  signal?.throwIfAborted();
  let graph:G;
  try{graph=await request.load();}
  catch(error){
    if(aborted(error,signal))throw error;
    const reason=refusalOf(error);
    if(reason===undefined)throw error;
    return refuse(reason);
  }
  signal?.throwIfAborted();
  if(canonical(graph.admission?.selection)!==canonical(request.selection))return refuse("selection-mismatch");
  const owners=new Map(request.registry.owners.map(owner=>[owner.name,owner]));
  for(const name of request.roots){
    const project=graph.projects[name];
    if(project===undefined)return refuse("unknown-project");
    const owner=owners.get(name);
    if(owner===undefined||project.root===undefined||flat(project.root)!==flat(owner.root))return refuse("registry-mismatch");
  }
  const again=await request.registryAgain();
  signal?.throwIfAborted();
  if(registryDigest(again.owners)!==registryDigest(request.registry.owners))return refuse("registry-moved");
  const reached=new Set<string>();
  for(const mode of schema.modes as readonly ("prototype"|"release")[]){
    let names:readonly string[];
    try{names=await request.prerequisites(graph,mode);}
    catch(error){
      if(aborted(error,signal))throw error;
      return refuse("closure-incomplete");
    }
    for(const name of names){
      if(graph.projects[name]===undefined)return refuse("closure-incomplete");
      reached.add(name);
    }
  }
  return {kind:"served",graph,prerequisites:reached.size};
}
