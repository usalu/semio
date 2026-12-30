import {realpathSync} from "node:fs";
import {basename} from "node:path";
import {landBaseProblemsV1,landChangesetV1,landClosureIdentityV1,landStageReceiptV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landChainOrderV1,landChainUnionV1,landClosedLockV1} from "../../🧺️batch/🟦️.ts";
import {landClosureSourcesV1} from "../../🧺️batch/📌️sources/🟦️.ts";
import {refuseStageRunV1} from "../📖️texts/🟦️.ts";

/** 🧺️ Reads a bounded disjoint batch and refuses every changed live base before it is used. */
export function stageBatchInputsV1(root:string,directories:readonly string[],policy:LandPolicyV1):Readonly<{changeset:LandChangesetV1;receipts:Readonly<Record<string,string>>}>{
 if(directories.length<2||directories.length>policy.cadence.batch.maximumChangesets)throw refuseStageRunV1("usage","usage");
 const real=directories.map(directory=>realpathSync(directory));
 if(new Set(real).size!==real.length)throw refuseStageRunV1("usage","usage");
 const rows=real.map(directory=>landChangesetV1(directory,policy)),ids=rows.map(row=>row.stage.id),names=new Set(ids);
 if(names.size!==ids.length||!rows[0]!.stage.closure||landClosureIdentityV1(rows)!==rows[0]!.stage.closure||rows.some(row=>row.stage.closure!==rows[0]!.stage.closure||row.stage.lockGroup!==undefined||Object.keys(row.stage.requires??{}).length||(row.stage.after??[]).some(id=>!names.has(id))))throw refuseStageRunV1("usage","usage");
 const order=landChainOrderV1(ids,rows.map(row=>row.stage.after??[]));
 if(order.cyclic.length)throw refuseStageRunV1("usage","usage");
 const paths=new Set<string>();
 for(const row of rows){
  if(landBaseProblemsV1(root,row).length)throw refuseStageRunV1("stale","stage.pinned-input-changed",{path:row.stage.id});
  for(const entry of row.entries){if(paths.has(entry.path))throw refuseStageRunV1("usage","usage");paths.add(entry.path);}
 }
 const ordered=order.order.map(index=>rows[index]!);
 return {changeset:landChainUnionV1(ordered,"batch"),receipts:Object.fromEntries(ordered.map(row=>[row.stage.id,landStageReceiptV1(row)]))};
}


/** 🔒️ A complete native lock closure plus independently pinned source follow-ups for an overlay. */
export type StageClosedLockSelectionV1=Readonly<{directories:readonly string[];followups?:readonly Readonly<{directory:string;receipt:string}>[]}>;

/** 🧷️ Checks the lock closure and applies reviewed follow-up preimages in order without changing its Cargo inputs. */
export async function stageClosedLockInputsV1(root:string,selection:StageClosedLockSelectionV1,policy:LandPolicyV1,signal?:AbortSignal):Promise<LandChangesetV1>{
 const invalid=()=>refuseStageRunV1("usage","usage"),stale=(path:string)=>refuseStageRunV1("stale","stage.pinned-input-changed",{path});
 const followups=selection.followups??[],{directories}=selection;
 if(directories.length<2||directories.length+followups.length>policy.cadence.batch.maximumChangesets)throw invalid();
 const real=[...directories,...followups.map(row=>row.directory)].map(directory=>realpathSync(directory));
 if(new Set(real).size!==real.length)throw invalid();
 const rows=real.slice(0,directories.length).map(directory=>landChangesetV1(directory,policy)),ids=new Set(rows.map(row=>row.stage.id));
 const lock=landClosedLockV1(rows);
 if(!lock||rows.some(row=>row.stage.after?.some(id=>id===row.stage.id||!ids.has(id))))throw invalid();
 const sourcePins=lock.stage.sourcePins;
 if(!sourcePins||lock.entries.some(entry=>basename(entry.path)!=="Cargo.lock"||Object.hasOwn(sourcePins,entry.path)))throw invalid();
 const chain=landChainOrderV1(rows.map(row=>row.stage.id),rows.map(row=>row.stage.after??[]));
 if(chain.cyclic.length)throw invalid();
 const ordered=chain.order.map(index=>rows[index]!),held=new Map<string,string|null>();
 for(const row of ordered){
  if(landBaseProblemsV1(root,row).length)throw stale(row.stage.id);
  for(const entry of row.entries){
   if(held.has(entry.path))throw invalid();
   held.set(entry.path,entry.after);
  }
 }
 if(!await landClosureSourcesV1(root,lock.stage,policy,signal))throw stale(lock.stage.id);
 for(const [index,review] of followups.entries()){
  signal?.throwIfAborted();
  const next=landChangesetV1(real[directories.length+index]!,policy),{stage}=next;
  if(ids.has(stage.id)||stage.after?.length||stage.takesBack?.length||stage.closure!==undefined||
    stage.lockGroup!==undefined||stage.requires!==undefined||stage.sourcePins!==undefined||stage.manifestInventory!==undefined||
    landStageReceiptV1(next)!==review.receipt||next.entries.some(entry=>
     policy.gates.rustExtensions.some(extension=>entry.path.endsWith(extension))||Object.hasOwn(sourcePins,entry.path)))throw invalid();
  if(landBaseProblemsV1(root,next,held).length)throw stale(stage.id);
  for(const entry of next.entries)held.set(entry.path,entry.after);
  ids.add(stage.id);
  ordered.push(next);
 }
 return landChainUnionV1(ordered,"batch");
}
