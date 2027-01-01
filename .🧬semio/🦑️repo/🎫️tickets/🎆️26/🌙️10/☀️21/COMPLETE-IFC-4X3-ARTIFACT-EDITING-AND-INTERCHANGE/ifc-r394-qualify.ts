/** 🧾 Defines native and real-browser qualification for authored IFC cavity shells. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {voidedBrepUpdates} from "./ifc-r394-voided-brep.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r394-auth");
export const pin="0ae5291a7f788b29ec3522832b94b3b46d60d6d5fe7faa9f3389579ab5da6821";
export const prior="b0373555719b5e6205411ebe51dc2f0aa830e100ce003af72c1b1559f9d11009";
export const sourcePin="60e065701e7b592fd1a8e676be315847edae1eca17b0a6617b559b7065284c01";
export const slices=[
 {engine:"native",files:["ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r394-voided-brep-binding.ts"]},
 {engine:"chromium",files:["ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r394",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:voidedBrepUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
