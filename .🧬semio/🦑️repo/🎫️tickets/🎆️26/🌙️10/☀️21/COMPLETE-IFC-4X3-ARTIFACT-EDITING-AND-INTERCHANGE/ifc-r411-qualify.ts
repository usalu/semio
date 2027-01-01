/** 🧾 Qualifies the exact scalar draft recovery and inherited IFC workflows. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {pin as priorPin,slices as previousSlices} from "./ifc-r410-qualify.ts";
import {readScalarDraftUpdates} from "./ifc-r411-scalar-draft.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r411-auth");
export const pin="3ebba60f269c1e3f79becf8bc12eceb841a14d6264445b16506f32a4a67c080e";
export const prior=priorPin;
export const sourcePin="67a15b08a1b886cfc59b59302996f3e0e99f774a8e7a3e123ae16b2c6119fc26";
export const slices=previousSlices.map(row=>({...row,files:[
 ...row.engine==="native"?["ifc-scalar-draft.test.ts","ifc-source-stage-journal.test.ts"]:["ifc-scalar-draft-browser.test.ts"],
 ...row.files,
]}));
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r411",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:readScalarDraftUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
