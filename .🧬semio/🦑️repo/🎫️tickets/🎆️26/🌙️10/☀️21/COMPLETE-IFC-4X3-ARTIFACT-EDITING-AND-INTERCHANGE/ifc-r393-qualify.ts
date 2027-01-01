/** 🧾 Defines native and real-browser qualification for authored IFC inner bounds. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {innerBoundUpdates} from "./ifc-r393-inner-bound.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r393-auth");
export const pin="b0373555719b5e6205411ebe51dc2f0aa830e100ce003af72c1b1559f9d11009";
export const prior="8789f5b34c928babf22027585c8e6b1f0c5792f624cfd9c1d6849a276f3ca170";
export const sourcePin="ee8d740c40215806b6b77d29abccbc0f5b6c4a607012308eaa8770247fbea834";
export const slices=[
 {engine:"native",files:["ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r393-inner-bound-binding.ts"]},
 {engine:"chromium",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r393",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:innerBoundUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
