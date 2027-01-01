/** 🧾 Defines native and real-browser qualification for cavity, bent-edge and split-face IFC previews. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {combinedUpdates} from "./ifc-r396-combined.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r396c-auth");
export const pin="1c24d8652370e35f767c6aee1bb811963e3b9c30349d54610a3eb8c16c7d04fa";
export const prior="b0373555719b5e6205411ebe51dc2f0aa830e100ce003af72c1b1559f9d11009";
export const sourcePin="5da40163039f9ce57ce6a644bb3df8287c48dcd8e963e1cc9e08f3f17f798af7";
export const slices=[
 {engine:"native",files:["ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r396-split-cap-tunnel-binding.ts"]},
 {engine:"chromium",files:["ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r396",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:combinedUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
