/** 🧾 Defines native and real-browser qualification for shared bent IFC edges. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {bentEdgeUpdates} from "./ifc-r395-bent-planar-edge.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r395-auth");
export const pin="503a83cc82da55bc5fed7b91243b2d45f226570db0c8fcde9da10fd7cc00522f";
export const prior="0ae5291a7f788b29ec3522832b94b3b46d60d6d5fe7faa9f3389579ab5da6821";
export const sourcePin="f2030aa9f2ad97cd7c135c1189fce81e8648f960e16bd96671e0276e25be6f90";
export const slices=[
 {engine:"native",files:["ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r395-bent-planar-edge-binding.ts"]},
 {engine:"chromium",files:["ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r395",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:bentEdgeUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
