import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-worker-replacement-candidate-stage");
const hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex");
const base=readFileSync(join(g,"bim-initial-registration-b5b48626ad1f04ead876.json"));
if(hash(base)!=="b5b48626ad1f04ead8768a0f3f6cd9617cf344a1aa4aeed699c8f3a2a0ef2c5d")throw Error("parent");
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🔁️replacement-candidate/🟦️.ts";
if(JSON.parse(base.toString()).changes.some((x:{path:string})=>x.path===path))throw Error("parent overlap");
const code=`//! 🔐 Retains an exact bounded candidate open until an owning transaction takes it.
type Identity=Readonly<{runtimeKey:string;requestId:string;previousClientId:string;candidateClientId:string}>;
type Limits=Readonly<{maximumEntries:number;maximumBytes:number;maximumItemBytes:number}>;
type Inspect=(wire:Uint8Array)=>Readonly<{runtimeKey:string;clientInstanceId:string}>|null;
type Entry=Readonly<{identity:Identity;wire:Uint8Array}>;
/** 📦 Holds copied candidate input without transferring Worker ownership. */
export function createReplacementCandidateCustodyV1(inspect:Inspect,limits:Limits) {
 if(!Number.isSafeInteger(limits.maximumEntries)||limits.maximumEntries<1||!Number.isSafeInteger(limits.maximumBytes)||limits.maximumBytes<1||!Number.isSafeInteger(limits.maximumItemBytes)||limits.maximumItemBytes<1||limits.maximumItemBytes>limits.maximumBytes)throw Error("replacement candidate: invalid limits");
 const entries=new Map<string,Entry>();let bytes=0;
 const valid=(id:Identity)=>[id.runtimeKey,id.requestId,id.previousClientId,id.candidateClientId].every(s=>typeof s==="string"&&s.length>0&&s.length<=512)&&id.previousClientId!==id.candidateClientId;
 const matches=(a:Identity,b:Identity)=>a.runtimeKey===b.runtimeKey&&a.requestId===b.requestId&&a.previousClientId===b.previousClientId&&a.candidateClientId===b.candidateClientId;
 function offer(id:Identity,wire:Uint8Array):boolean {
  if(!valid(id)||!(wire instanceof Uint8Array)||wire.byteLength===0||wire.byteLength>limits.maximumItemBytes||wire.byteLength>limits.maximumBytes-bytes||entries.size>=limits.maximumEntries||entries.has(id.runtimeKey))return false;
  const captured={...id},retained=wire.slice();let found:ReturnType<Inspect>;try{found=inspect(retained.slice())}catch{return false}
  if(found===null||found.runtimeKey!==captured.runtimeKey||found.clientInstanceId!==captured.candidateClientId||retained.byteLength>limits.maximumBytes-bytes||entries.size>=limits.maximumEntries||entries.has(captured.runtimeKey))return false;
  entries.set(captured.runtimeKey,{identity:captured,wire:retained});bytes+=retained.byteLength;return true;
 }
 function remove(id:Identity):Entry|undefined {
  const entry=entries.get(id.runtimeKey);if(!entry||!matches(entry.identity,id))return undefined;
  entries.delete(id.runtimeKey);bytes-=entry.wire.byteLength;return entry;
 }
 return {offer,take:(id:Identity)=>remove(id)?.wire,discard:(id:Identity)=>remove(id)!==undefined};
}
`;
mkdirSync(stage,{recursive:true});const after=hash(code);writeFileSync(join(stage,after),code);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:[{path,before:null,after,source:"object"}]},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(base),review:hash(review),after}));
