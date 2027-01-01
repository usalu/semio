/** 🧾 Defines qualification for small authored Type texture reuse. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {texturedTypeCacheUpdates} from "./ifc-r406-textured-type-cache.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r406-auth");
export const pin="d79d91828cb84a23941b1dcec6b213ce9c10ce0a5460f90ef92aea16414b4611";
export const prior="4ea476ed415db73795470ccfa9cc9101c285a072b3f9e6f46797169d87fe050a";
export const sourcePin="79db530eefa947a9a71307389a314ff893f0eead90100c9b84cd9d9baacfd8f9";
export const slices=[
 {engine:"native",files:["ifc-textured-type-preview-cache.test.ts","ifc-type-solid-source-demand.test.ts","ifc-candidate-preview-rotation.test.ts","ifc-candidate-preview-source.test.ts","ifc-preview-source-read-once.test.ts","ifc-local-placement.test.ts","ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r406-textured-type-cache-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-textured-type-preview-cache-browser.test.ts","ifc-wall-authoring-browser.test.ts","ifc-slab-dimensions-history-browser.test.ts","ifc-geometry-numeric-noop-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-author-source-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-textured-type-preview-cache-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r406",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:async()=>(await texturedTypeCacheUpdates()).delta,
});
export {fingerprint};
if(import.meta.main)await run();
