/** 🧾 Defines qualification for exact IFC rotation and bounded Type source demand. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {combinedRotationDemandUpdates} from "./ifc-r405-combined.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r405-auth");
export const pin="4ea476ed415db73795470ccfa9cc9101c285a072b3f9e6f46797169d87fe050a";
export const prior="488b4092d9e6ecee21af95a7270fbb696e09827ddd5ac3fdd40e6b8a9649e738";
export const sourcePin="bf1dd79b444129504b0802f22273c8ab150808632be3566567a16ed7916bf2f9";
export const slices=[
 {engine:"native",files:["ifc-type-solid-source-demand.test.ts","ifc-candidate-preview-rotation.test.ts","ifc-candidate-preview-source.test.ts","ifc-preview-source-read-once.test.ts","ifc-local-placement.test.ts","ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r405-type-source-demand-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-wall-authoring-browser.test.ts","ifc-slab-dimensions-history-browser.test.ts","ifc-geometry-numeric-noop-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-author-source-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r405",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:async()=>(await combinedRotationDemandUpdates()).updates,
});
export {fingerprint};
if(import.meta.main)await run();
