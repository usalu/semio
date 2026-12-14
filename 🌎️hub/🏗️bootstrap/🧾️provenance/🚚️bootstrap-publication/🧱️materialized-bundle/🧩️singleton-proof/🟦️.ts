import {createHash} from "node:crypto";
import {canonicalPhaseJsonV1} from "../../../♻️phase-receipts/🟦️.ts";

type Identity=Readonly<{pluginId:string;packageId:string;version:string;component:Readonly<{sha256:string}>;descriptor:Readonly<{sha256:string}>;receipt:unknown}>;
type Canonical=Readonly<{canonical:string;sha256:string}>;
export type RetainedSingletonEvidenceV1=Readonly<{version:1;sourceCutDigest:string;packages:readonly Readonly<{pluginId:string;packageId:string;version:string;componentSha256:string;descriptorSha256:string;receipt:Canonical;componentCompiler:Canonical;descriptorEmitter:Canonical}>[]}>;
const canonical=(value:unknown):Canonical=>{const text=canonicalPhaseJsonV1(value);if(!text||text.length>1048576)throw Error("Bounded retained evidence required");return Object.freeze({canonical:text,sha256:createHash("sha256").update(text).digest("hex")});};

/** 🧾️ Captures canonical compiler selections while the retained producer owns their observations. */
export function captureRetainedSingletonEvidenceV1(sourceCutDigest:string,packages:readonly Readonly<{row:Identity;componentCompiler:unknown;descriptorEmitter:unknown}>[]):RetainedSingletonEvidenceV1{
 if(!/^[a-f0-9]{64}$/u.test(sourceCutDigest)||!packages.length||packages.length>256)throw Error("Exact retained evidence scope required");
 return Object.freeze({version:1,sourceCutDigest,packages:Object.freeze(packages.map(({row,componentCompiler,descriptorEmitter})=>Object.freeze({pluginId:row.pluginId,packageId:row.packageId,version:row.version,componentSha256:row.component.sha256,descriptorSha256:row.descriptor.sha256,receipt:canonical(row.receipt),componentCompiler:canonical(componentCompiler),descriptorEmitter:canonical(descriptorEmitter)})))});
}

/** 🔗️ Checks evidence against the selected materialized singleton rows within the held producer scope. */
export function assertRetainedSingletonEvidenceV1(evidence:RetainedSingletonEvidenceV1,sourceCutDigest:string,rows:readonly Identity[]):void{
 if(evidence.version!==1||evidence.sourceCutDigest!==sourceCutDigest||!rows.length||evidence.packages.length!==rows.length)throw Error("Exact retained singleton evidence scope required");
 const remaining=new Map(rows.map(row=>[row.pluginId,row]));if(remaining.size!==rows.length)throw Error("Unique retained singleton rows required");
 for(const item of evidence.packages){const row=remaining.get(item.pluginId);if(!row||row.packageId!==item.packageId||row.version!==item.version||row.component.sha256!==item.componentSha256||row.descriptor.sha256!==item.descriptorSha256||canonical(row.receipt).canonical!==item.receipt.canonical)throw Error("Retained singleton evidence differs from its selected package");
  for(const field of [item.receipt,item.componentCompiler,item.descriptorEmitter]){let value:unknown;try{value=JSON.parse(field.canonical);}catch{throw Error("Canonical retained evidence required");}const actual=canonical(value);if(actual.canonical!==field.canonical||actual.sha256!==field.sha256)throw Error("Canonical retained evidence differs from its digest");}
  remaining.delete(item.pluginId);
 }
 if(remaining.size)throw Error("Complete retained singleton evidence required");
}
