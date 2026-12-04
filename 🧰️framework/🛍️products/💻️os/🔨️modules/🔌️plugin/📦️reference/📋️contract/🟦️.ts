import { admitTranspileReceiptV1, verifyPublishedCoresV1 } from "../../🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

export type CoreV1 = Readonly<{path:string;bytes:number;sha256:string}>;
export type PublishedReferenceV1 = Readonly<{version:1;identity:"published";pluginId:string;mode:"prototype"|"release";componentReceiptSha256:string;rawComponentSha256:string;cores:readonly CoreV1[]}>;
/** 🛂️ Admits a finite published identity with a distinct, sorted core roster. */
export function admitPublishedReferenceV1(value:unknown):PublishedReferenceV1 {
  const errors=validateJsonSchemaSubset(schema,value);
  if(errors.length)throw Error(`Invalid published reference: ${errors.join("; ")}`);
  const result=value as PublishedReferenceV1;
  if(result.cores.some((row,index)=>index>0&&result.cores[index-1]!.path>=row.path))throw Error("Distinct sorted published cores required");
  return result;
}

/** 🔗️ Requires the selected model identity and exact browser bytes to agree with the admitted receipt. */
export function verifyReferencePairV1(value:unknown, mode:"prototype"|"release", componentReceiptSha256:string, rawComponentSha256:string, cores:readonly CoreV1[]):void {
  const receipt=admitTranspileReceiptV1(value);
  if(receipt.profile!==mode||receipt.rawComponentSha256!==rawComponentSha256||receipt.componentReceiptSha256!==componentReceiptSha256)throw Error("Model and browser publication receipts differ");
  verifyPublishedCoresV1(receipt,cores);
}
