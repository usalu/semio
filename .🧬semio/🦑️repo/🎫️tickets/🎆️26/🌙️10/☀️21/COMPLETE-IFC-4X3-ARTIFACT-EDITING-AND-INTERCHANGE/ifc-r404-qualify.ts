/** 🧾 Defines qualification for native rotation on pre-existing private IFC placements. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {rotationSourceUpdates} from "./ifc-r404-rotation-source.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r404-auth");
export const pin="c7ace1709b74e4cda13280e17e20838fd7092855fe64d547a8b4331e22e3b35c";
export const prior="488b4092d9e6ecee21af95a7270fbb696e09827ddd5ac3fdd40e6b8a9649e738";
export const sourcePin="cf8abf236a37454cfaaf286b33c3181ad69b208e2d26e82b4b43ae88a319cf57";
export const slices=[
 {engine:"native",files:["ifc-candidate-preview-rotation.test.ts","ifc-candidate-preview-source.test.ts","ifc-preview-source-read-once.test.ts","ifc-local-placement.test.ts","ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r404-rotation-source-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-author-source-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r404",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:async()=>(await rotationSourceUpdates()).delta,
});
export {fingerprint};
if(import.meta.main)await run();
