/** 🧬 Ticket-only exact ownership projection, not a general IFC fingerprint. */
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {privateLabelSnapshotOverlayV1} from "./native-private-label-snapshot-overlay";

export {snapshotLabelOwnershipV1,samePrivateLabelV1} from "./native-private-label-equivalence-core";
const ownerPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),donor=resolve(import.meta.dirname,"native-private-label-equivalence-core.ts");
const anchor='  return {revision,...address,raw,type:"IFCLABEL" as const,unit:"absent" as const,value:proof.value};';
/** 🧷 Register a guarded in-memory owner cut for focused tests only. */
export function labelEquivalenceOverlayV1(base:string){
 let source=privateLabelSnapshotOverlayV1(base);
 if(source.split(anchor).length!==2)throw Error("ifc.label.equivalence-overlay");
 source=`import {snapshotLabelOwnershipV1} from ${JSON.stringify(donor)};\n`+source.replace(anchor,'  const ownership=await snapshotLabelOwnershipV1(captured,address,control,check);check();\n  return Object.freeze({revision,...address,raw,type:"IFCLABEL" as const,unit:"absent" as const,value:proof.value,owner:this.#owner,ownership});');
 return source;
}
export function registerLabelEquivalenceV1(){
 const source=labelEquivalenceOverlayV1(readFileSync(ownerPath,"utf8"));
 plugin({name:"private-label-equivalence-v1",setup(build){build.onLoad({filter:new RegExp("^"+ownerPath.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents:source,loader:"ts",resolveDir:dirname(ownerPath)}))}});
}
