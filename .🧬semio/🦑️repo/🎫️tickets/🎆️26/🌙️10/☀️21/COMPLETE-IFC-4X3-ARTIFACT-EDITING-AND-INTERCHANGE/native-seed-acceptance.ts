/** 🧾 Ticket-only native seed contract; owner assertions are prerequisites, not generated authority. */
import type { WireFrontierSummary } from "@semio-tech/framework-replication";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import type { CheckpointEvidenceV1 } from "./ifc-checkpoint-owner-wire";

type Scope = Readonly<{spaceId:string; documentId:string}>;
type Frontier = WireFrontierSummary;
type Genesis = Readonly<{scope:Scope; checkpointId:string; descriptorDigestV1:string; eventSeqFirst:number; eventSeqLast:number; eventIds:readonly string[]; head:number; frontier:Frontier}>;
type Insert = Readonly<{expressId:number; head:number; frontier:Frontier}>;
type Wall = Insert & Readonly<{entity:"IFCWALL"; globalId:string}>;
type Checkpoint = CheckpointEvidenceV1 & Readonly<{frontier:Frontier}>;
type Source = Readonly<{checkpointId:string; aggregateSha256:string; expressId:number; globalId:string; independentlyValid:true}>;
export type NativeSeedFactsV1 = Readonly<{scope:Scope; genesis:Genesis; insert:Insert; wall:Wall; checkpoint:Checkpoint; source:Source}>;

/** 🔐 Implemented only by the owning runner and session; no bearer or synthetic receipt crosses this interface. */
export interface NativeSeedOwnerV1 {
  assertCurrent():void;
  genesis(signal:AbortSignal):Promise<Genesis>;
  insert(signal:AbortSignal):Promise<Insert>;
  retype(expressId:number, signal:AbortSignal):Promise<Wall>;
  checkpoint(signal:AbortSignal):Promise<Checkpoint>;
  source(signal:AbortSignal):Promise<Source>;
}
const exact=(v:unknown,keys:string[]):v is Record<string,any>=>!!v && typeof v==="object" && !Array.isArray(v) && Object.getPrototypeOf(v)===Object.prototype && Object.keys(v).sort().join(",")===keys.sort().join(",");
const id=(v:unknown)=>typeof v==="string" && v.length>0 && v.length<=256;
const hash=(v:unknown)=>typeof v==="string" && /^[0-9a-f]{64}$/u.test(v);
const num=(v:unknown,min=0)=>typeof v==="number" && Number.isSafeInteger(v) && v>=min;
const guid=(v:unknown)=>typeof v==="string" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(v);
const scope=(v:unknown):v is Scope=>exact(v,["spaceId","documentId"]) && id(v.spaceId) && id(v.documentId);
const sameScope=(a:Scope,b:Scope)=>a.spaceId===b.spaceId && a.documentId===b.documentId;
const frontier=(v:unknown,doc:string,head:number):v is Frontier=>exact(v,["document_id","head_edit_ordinal","head_edit_id","last_commit_seq","chain_hash"]) && v.document_id===doc && num(v.head_edit_ordinal) && typeof v.head_edit_id==="string" && v.head_edit_id.length<=256 && v.last_commit_seq===head && Array.isArray(v.chain_hash) && v.chain_hash.length===32 && v.chain_hash.every((x:unknown)=>num(x) && (x as number)<=255);

/** 🪢 Checks closed non-secret facts; authenticated issuance and source binding remain owner responsibilities. */
export function validateNativeSeedFactsV1(v:unknown):asserts v is NativeSeedFactsV1 {
  if(!exact(v,["scope","genesis","insert","wall","checkpoint","source"]) || !scope(v.scope)) throw Error("seed.fields");
  const {genesis:g,insert:i,wall:w,checkpoint:c,source:s}=v, doc=v.scope.documentId;
  if(!exact(g,["scope","checkpointId","descriptorDigestV1","eventSeqFirst","eventSeqLast","eventIds","head","frontier"]) || !scope(g.scope) || !sameScope(v.scope,g.scope) || !hash(g.checkpointId) || !hash(g.descriptorDigestV1) || !num(g.eventSeqFirst) || !num(g.eventSeqLast) || g.eventSeqLast-g.eventSeqFirst!==2 || !Array.isArray(g.eventIds) || g.eventIds.length!==3 || !g.eventIds.every(id) || new Set(g.eventIds).size!==3 || g.head!==0 || (!frontier(g.frontier,doc,0) || g.frontier.head_edit_ordinal!==0 || g.frontier.head_edit_id!=="" || g.frontier.chain_hash.some((n:number)=>n!==0))) throw Error("seed.genesis");
  if(!exact(i,["expressId","head","frontier"]) || !num(i.expressId,1) || !num(i.head,1) || !frontier(i.frontier,doc,i.head)) throw Error("seed.insert");
  if(!exact(w,["expressId","head","frontier","entity","globalId"]) || w.entity!=="IFCWALL" || w.expressId!==i.expressId || !guid(w.globalId) || !num(w.head,1) || w.head<=i.head || !frontier(w.frontier,doc,w.head)) throw Error("seed.wall");
  if(!exact(c,["spaceId","documentId","checkpointId","descriptorDigestV1","head","aggregateSha256","frontier"]) || c.spaceId!==v.scope.spaceId || c.documentId!==doc || !hash(c.checkpointId) || !hash(c.descriptorDigestV1) || !hash(c.aggregateSha256) || c.checkpointId===g.checkpointId || c.descriptorDigestV1!==g.descriptorDigestV1 || c.head!==w.head || !frontier(c.frontier,doc,c.head) || !sameOriginalFrontier(c.frontier,w.frontier)) throw Error("seed.checkpoint");
  if(!exact(s,["checkpointId","aggregateSha256","expressId","globalId","independentlyValid"]) || s.checkpointId!==c.checkpointId || s.aggregateSha256!==c.aggregateSha256 || s.expressId!==w.expressId || s.globalId!==w.globalId || s.independentlyValid!==true) throw Error("seed.source");
}

/** 🌱 Runs the pre-B step while one captured owner remains live across every async boundary. */
export async function nativeSeedBeforeBV1(scopeValue:Scope, owner:NativeSeedOwnerV1, caller:AbortSignal):Promise<NativeSeedFactsV1> {
  const signal=AbortSignal.any([caller,AbortSignal.timeout(30_000)]);
  const check=()=>{signal.throwIfAborted();owner.assertCurrent();signal.throwIfAborted();};
  const step=async<T>(run:()=>Promise<T>):Promise<T>=>{
    check();
    const value=await new Promise<T>((resolve,reject)=>{
      const abort=()=>reject(signal.reason);
      signal.addEventListener("abort",abort,{once:true});
      if(signal.aborted) abort();
      else void Promise.resolve().then(()=>{check();return run();}).then(resolve,reject).finally(()=>signal.removeEventListener("abort",abort));
    });
    check(); return structuredClone(value);
  };
  if(!scope(scopeValue)) throw Error("seed.scope");
  const heldScope=structuredClone(scopeValue);
  const genesis=await step(()=>owner.genesis(signal));
  if(!exact(genesis,["scope","checkpointId","descriptorDigestV1","eventSeqFirst","eventSeqLast","eventIds","head","frontier"]) || !scope(genesis.scope) || !sameScope(heldScope,genesis.scope) || !hash(genesis.checkpointId) || !hash(genesis.descriptorDigestV1) || !num(genesis.eventSeqFirst) || !num(genesis.eventSeqLast) || genesis.eventSeqLast-genesis.eventSeqFirst!==2 || !Array.isArray(genesis.eventIds) || genesis.eventIds.length!==3 || !genesis.eventIds.every(id) || new Set(genesis.eventIds).size!==3 || genesis.head!==0 || (!frontier(genesis.frontier,heldScope.documentId,0) || genesis.frontier.head_edit_ordinal!==0 || genesis.frontier.head_edit_id!=="" || genesis.frontier.chain_hash.some(n=>n!==0))) throw Error("seed.genesis");
  const insert=await step(()=>owner.insert(signal));
  if(!exact(insert,["expressId","head","frontier"]) || !num(insert.expressId,1) || !num(insert.head,1) || !frontier(insert.frontier,heldScope.documentId,insert.head)) throw Error("seed.insert");
  const wall=await step(()=>owner.retype(insert.expressId,signal));
  if(!exact(wall,["expressId","head","frontier","entity","globalId"]) || wall.entity!=="IFCWALL" || wall.expressId!==insert.expressId || !guid(wall.globalId) || !num(wall.head,1) || wall.head<=insert.head || !frontier(wall.frontier,heldScope.documentId,wall.head)) throw Error("seed.wall");
  const checkpoint=await step(()=>owner.checkpoint(signal));
  const source=await step(()=>owner.source(signal));
  const result={scope:heldScope,genesis,insert,wall,checkpoint,source};
  validateNativeSeedFactsV1(result); check(); return result;
}
