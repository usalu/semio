import {bindCatalogV1,textV1} from "@semio-tech/process/build/language/catalog";
import texts from "./📖️texts/🔣️.json";

/** 📖️ The English and German texts of the pinned release CAD acceptance refusal. */
export const HUB_ACCEPTANCE_TEXTS_V1=bindCatalogV1("hub-acceptance",texts);

/** 🎯 Checks the exact Hub release target across the repo and issued Nx command selections. */
export function liveReleaseSelectionAcceptedV1(selection:readonly string[]):boolean {
  const [command,operation,target,...options]=selection;
  if((command!=="repo"&&command!=="nx")||operation!=="run"||target!=="os-hub-ts:test-authenticated-cad")return false;
  const remaining=options.filter(option=>option!=="--configuration=release");
  if(options.length-remaining.length>1)return false;
  return remaining.length===0||(command==="nx"&&remaining.length===1&&/^--parallel=[1-9][0-9]*$/u.test(remaining[0]!));
}

/** 🔭️ Holds every observed coordinate of the pinned release CAD acceptance gate. */
export type PinnedReleaseObservedV1=Readonly<{role:string;selection:readonly string[]|undefined;buildMode:string;snapshotMode:string|undefined;snapshotMarker:boolean;roots:readonly [string,string,string,string];gate:string|undefined}>;

/** 🚧️ Names the failing gate coordinates with the values observed there; empty when the gate admits: the run holds one pinned source generation (a snapshot marker, never the off switch) whose repository, code and source roots are the same one root, so later edits of the live tree can neither cancel nor feed it. */
export function pinnedReleaseRefusalsV1(observed:PinnedReleaseObservedV1):readonly Readonly<{coordinate:string;values:Readonly<Record<string,string>>}>[] {
  const [live,repository,code,source]=observed.roots,failed:{coordinate:string;values:Record<string,string>}[]=[],add=(coordinate:string,values:Record<string,string>={})=>{failed.push({coordinate,values});};
  if(observed.role!=="build-orchestration")add("role",{actual:observed.role});
  if(observed.selection===undefined||!liveReleaseSelectionAcceptedV1(observed.selection))add("selection",{actual:observed.selection===undefined?"none":observed.selection.join(" ")});
  if(observed.buildMode!=="release")add("build-mode",{actual:observed.buildMode});
  if(observed.snapshotMode!==undefined&&["off","0","false"].includes(observed.snapshotMode))add("snapshot-mode",{actual:observed.snapshotMode});
  if(!observed.snapshotMarker)add("snapshot-marker");
  for(const [coordinate,actual] of [["repository-root",repository],["code-root",code],["source-root",source]]as const)if(actual!==live)add(coordinate,{actual,expected:live});
  if(observed.gate!=="1")add("gate",{actual:observed.gate??"unset"});
  return failed;
}

/** 🗣️ Renders the refusal in English and German, joined by a slash, because the gate has no default language. */
export function pinnedReleaseRefusalTextV1(refusals:ReturnType<typeof pinnedReleaseRefusalsV1>):string {
  return (["en","de"]as const).map(language=>textV1(HUB_ACCEPTANCE_TEXTS_V1.catalog,"refused",language,{coordinates:refusals.map(row=>row.coordinate).join(", "),details:refusals.map(row=>textV1(HUB_ACCEPTANCE_TEXTS_V1.catalog,"coordinate."+row.coordinate,language,row.values)).join(" ")})).join(" / ");
}

/** 🧷️ Binds a held receipt to the issued original, declared receipt and snapshot marker. */
export function heldReceiptBindingV1(value:Readonly<{marker:string|undefined;digest:string|undefined;receipt:string|undefined;declared:string|undefined;original:string|undefined;origin:string|undefined;consistent:boolean}>):boolean{return typeof value.marker==="string"&&value.marker.length>0&&value.marker===value.digest&&typeof value.receipt==="string"&&value.receipt.length>0&&value.receipt===value.declared&&typeof value.original==="string"&&value.original.length>0&&value.original===value.origin&&value.consistent;}
