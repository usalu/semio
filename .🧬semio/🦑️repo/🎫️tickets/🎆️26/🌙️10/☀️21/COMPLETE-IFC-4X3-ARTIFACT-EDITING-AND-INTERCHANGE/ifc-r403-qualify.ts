/** 🧾 Defines native and real-browser qualification for exact prepared IFC placement previews. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {previewReadUpdates} from "./ifc-r403-preview-read-once.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r403-auth");
export const pin="488b4092d9e6ecee21af95a7270fbb696e09827ddd5ac3fdd40e6b8a9649e738";
export const prior="844867b92ee0a7eb05bb9e8f49d493e45f64ae891d341024e223af378ac2b1ec";
export const sourcePin="40c1345f1514bc3318af725906ca86a0d3c00bada775d83078d738e97da1ce0f";
export const slices=[
 {engine:"native",files:["ifc-candidate-preview-source.test.ts","ifc-preview-source-read-once.test.ts","ifc-local-placement.test.ts","ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r403-preview-read-once-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-solid-placement-preview-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-author-source-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r403",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:async()=>(await previewReadUpdates()).delta,
});
export {fingerprint};
if(import.meta.main)await run();
