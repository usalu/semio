import assert from "node:assert/strict";
import {basename,dirname,isAbsolute,join} from "node:path";
import {bimIfcPreviewReviewPinV1,bimReleaseFollowupCountV1,bimReleaseToolingReviewPinV1} from "./bim-candidate-source-run.ts";
import {bimIfcGeometryFinalSourceNameV1} from "./bim-final-source.ts";
import {compileJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./bim-source-layer-review.schema.json";

const digest=/^[a-f0-9]{64}$/u;
const sha=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");
const decode=(value:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(value));
const validate=compileJsonSchemaSubset(schema);
const dependencies=new Set(["Cargo.toml","Cargo.lock","config.toml","package.json","pnpm-lock.yaml","bun.lock","bun.lockb","package-lock.json","yarn.lock"]);
type Row={path:string;before:string|null;after:string;stage:"guest"|"host";source?:"object"|"live"};
type Receipt={schema:string;digest:string;origin:string;root:string;sourceCut:string;closure:string;reportPin:string;reviewPin:string;followups:string[];sourceLayer:{parentReceipt:string;parentDigest:string;reviewReceipt:string;receipt:string;closure:string}};
type Read=(path:string)=>Promise<Uint8Array|undefined>;
export const ifcSuccessorNamesV1=Object.freeze({
  preview:"bim-candidate-source-ifc-preview.json",
  preceding:"bim-candidate-source-dxf-inflate.json",
  overlay:"bim-candidate-source-ifc-geometry-outline.json",
  final:bimIfcGeometryFinalSourceNameV1,
} as const);
export const ifcSuccessorDraftPinV1="597f4e63dad9732396550c539bdebaab565ad8c8b66d469799f3b46ebe59045e";

function safePath(path:string){
 const parts=path.split("/");
 return !isAbsolute(path)&&!/[\\:\0]/u.test(path)&&parts.every(part=>part&&part!=="."&&part!=="..")&&!parts.includes(".cargo")&&!dependencies.has(basename(path))&&new TextEncoder().encode(path).length<=256;
}
function checkedReview(bytes:Uint8Array,pin:string):{changes:Row[]} {
 assert.equal(sha(bytes),pin,"Review digest changed");
 const review=decode(bytes);assert.deepEqual(validate.validate(review),[],"Invalid reviewed layer");
 const rows=review.changes as Row[],paths=new Set<string>();
 for(const row of rows){assert.ok(safePath(row.path)&&!paths.has(row.path)&&row.before!==row.after&&row.source==="object","Unsafe reviewed layer");paths.add(row.path)}
 assert.ok(rows.some(row=>row.stage==="guest")&&rows.some(row=>row.stage==="host"),"Missing reviewed layer stage");
 return review;
}

/** 🧭 Inspects a successor plan without writing receipts, applying layers, or launching a build. */
export async function inspectBimIfcSuccessorV1(input:{
 root:string;draftPath:string;reviewPath:string;reviewPin:string;toolingPath:string;previewPin?:string;reportPin:string;approvalPin:string;signal:AbortSignal;
},read:Read) {
 const {root,signal}=input;
 assert.ok(isAbsolute(root)&&isAbsolute(input.draftPath)&&isAbsolute(input.reviewPath)&&isAbsolute(input.toolingPath),"Expected absolute reviewed paths");
 assert.ok([input.reviewPin,input.reportPin,input.approvalPin].every(pin=>digest.test(pin))&&(!input.previewPin||digest.test(input.previewPin)),"Expected exact receipt pins");
 assert.ok(ifcSuccessorNamesV1.final==="bim-candidate-source-ifc-geometry-release.json"&&String(ifcSuccessorNamesV1.final)!=="bim-candidate-source-release.json","Independent successor collides with r09");
 const outputs=[join(root,ifcSuccessorNamesV1.overlay),join(root,ifcSuccessorNamesV1.final)];
 assert.ok(new Set(outputs).size===2&&outputs.every(path=>dirname(path)===root),"Invalid independent output paths");
 signal.throwIfAborted();
 const [draftBytes,reviewBytes,toolBytes,previewBytes,precedingBytes,overlayExists,finalExists]=await Promise.all([
  read(input.draftPath),read(input.reviewPath),read(input.toolingPath),read(join(root,ifcSuccessorNamesV1.preview)),
  read(join(root,ifcSuccessorNamesV1.preceding)),read(outputs[0]!),read(outputs[1]!),
 ]);
 signal.throwIfAborted();
 assert.ok(draftBytes&&reviewBytes&&toolBytes,"Missing reviewed source inputs");
 const draft=checkedReview(draftBytes,ifcSuccessorDraftPinV1),review=checkedReview(reviewBytes,input.reviewPin),tool=checkedReview(toolBytes,bimReleaseToolingReviewPinV1);
 const selected=new Map(review.changes.map(row=>[row.path,row]));
 for(const prior of draft.changes){const next=selected.get(prior.path);assert.ok(next&&next.before===prior.before&&next.stage===prior.stage,"Successor dropped or rebased a reviewed path: "+prior.path)}
 assert.ok(!finalExists||overlayExists,"Final successor receipt has no overlay parent");
 const previewPath=join(root,ifcSuccessorNamesV1.preview),priorPath=join(root,ifcSuccessorNamesV1.preceding);
 if(!previewBytes||!precedingBytes){assert.ok(!overlayExists&&!finalExists,"Successor receipts have no preview parent");return {status:"waiting-parent" as const,previewPath,priorPath,outputs,reviewPin:input.reviewPin}}
 if(!input.previewPin)return {status:"waiting-preview-pin" as const,previewPath,priorPath,outputs,reviewPin:input.reviewPin};
 assert.equal(sha(previewBytes),input.previewPin,"IFC preview receipt digest changed");
 const preview=decode(previewBytes) as Receipt,previous=decode(precedingBytes) as Receipt;
 const valid=(source:Receipt)=>source.schema==="semio.bim.candidate-source/v1"&&[source.digest,source.sourceCut,source.closure,source.reportPin,source.reviewPin].every(pin=>digest.test(pin))&&isAbsolute(source.origin)&&isAbsolute(source.root)&&Array.isArray(source.followups)&&source.followups.every(pin=>digest.test(pin));
 assert.ok(valid(preview)&&valid(previous),"Invalid parent source receipt");
 assert.ok(preview.reportPin===input.reportPin&&preview.reviewPin===input.approvalPin&&previous.reportPin===input.reportPin&&previous.reviewPin===input.approvalPin,"Parent approval differs");
 assert.ok(preview.sourceCut===previous.sourceCut&&preview.closure===previous.closure&&preview.sourceLayer?.reviewReceipt===bimIfcPreviewReviewPinV1&&preview.sourceLayer.parentReceipt===sha(precedingBytes)&&preview.sourceLayer.parentDigest===previous.digest&&digest.test(preview.sourceLayer.receipt)&&digest.test(preview.sourceLayer.closure),"IFC preview does not extend its exact prior receipt");
 assert.deepEqual(preview.followups,[...previous.followups,preview.sourceLayer.receipt],"IFC preview followups differ");
 assert.equal(preview.followups.length+2,bimReleaseFollowupCountV1,"Successor would not meet existing build followup count");
 const checkExisting=(raw:Uint8Array,parentBytes:Uint8Array,parent:Receipt,reviewPin:string)=>{
  const child=decode(raw) as Receipt;assert.ok(valid(child)&&child.sourceCut===parent.sourceCut&&child.closure===parent.closure&&child.reportPin===parent.reportPin&&child.reviewPin===parent.reviewPin,"Invalid existing successor receipt");
  assert.ok(child.sourceLayer?.parentReceipt===sha(parentBytes)&&child.sourceLayer.parentDigest===parent.digest&&child.sourceLayer.reviewReceipt===reviewPin&&digest.test(child.sourceLayer.receipt)&&digest.test(child.sourceLayer.closure),"Existing successor parent or review changed");
  assert.deepEqual(child.followups,[...parent.followups,child.sourceLayer.receipt],"Existing successor followups changed");return child;
 };
 if(overlayExists){const overlay=checkExisting(overlayExists,previewBytes,preview,input.reviewPin);if(finalExists)checkExisting(finalExists,overlayExists,overlay,bimReleaseToolingReviewPinV1)}
 for(const row of [...review.changes,...tool.changes]){signal.throwIfAborted();const bytes=await read(join(root,"sheet-objects",row.after));assert.ok(bytes&&sha(bytes)===row.after,"Missing reviewed object "+row.path)}
 return {status:"preflight-only" as const,previewPath,previewPin:input.previewPin,outputs,existing:{overlay:!!overlayExists,final:!!finalExists},reviewPin:input.reviewPin,
  steps:[{script:"bim-candidate-layer.ts",parent:previewPath,parentPin:input.previewPin,review:input.reviewPath,reviewPin:input.reviewPin,output:outputs[0]},
         {script:"bim-candidate-layer.ts",parent:outputs[0],parentPin:"<first-layer-receipt-sha256>",review:input.toolingPath,reviewPin:bimReleaseToolingReviewPinV1,output:outputs[1]}],
  requiredSelector:{name:ifcSuccessorNamesV1.final,profile:"standard"},requires:["verified-parent-snapshot","exact-layer-preimages","approved-successor-selection","existing-build-and-evidence-gates"]} as const;
}
