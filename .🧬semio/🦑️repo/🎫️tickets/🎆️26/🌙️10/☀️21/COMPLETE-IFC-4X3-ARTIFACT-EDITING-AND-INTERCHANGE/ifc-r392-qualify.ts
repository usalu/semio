/** 🧾 Defines native and real-browser qualification for concave authored IFC caps. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {concaveFaceUpdates} from "./ifc-r392-concave-face.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r392-auth");
export const pin="8789f5b34c928babf22027585c8e6b1f0c5792f624cfd9c1d6849a276f3ca170";
export const prior="2950ba188f3af347a5dcd83eb2af6c954bcd07ae70ce28e0ded02a785361191b";
export const sourcePin="b5d77b7ca3d97d91b455dd4fe451c9511e0b7fea733c758cf1c9522a084a7345";
export const slices=[
 {engine:"native",files:["ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r392-concave-face-binding.ts"]},
 {engine:"chromium",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-concave-face-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-concave-face-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r392",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:concaveFaceUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
