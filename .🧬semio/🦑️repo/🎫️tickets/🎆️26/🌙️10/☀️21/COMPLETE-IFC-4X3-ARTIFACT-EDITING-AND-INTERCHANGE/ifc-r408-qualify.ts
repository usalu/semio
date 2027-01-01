/** 🧾 Defines qualification for request-driven IFC worker evaluators. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {thinHeaderWorkerUpdates} from "./ifc-r408-thin-header-worker.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r408-auth");
export const pin="d302acc64cd739cde0080d7095408630071c8dfe857531424157b8cefd5833cc";
export const prior="d79d91828cb84a23941b1dcec6b213ce9c10ce0a5460f90ef92aea16414b4611";
export const sourcePin="b0244796b8316d26af37c1652873a6d53385ef2cb3d371a8a06d489ae107a033";
export const slices=[
 {engine:"native",files:["ifc-worker-thin-header-build.test.ts","ifc-worker-deferred-protocol.test.ts","ifc-worker-deferred-edition-build.test.ts","ifc-textured-type-preview-cache.test.ts","ifc-type-solid-source-demand.test.ts","ifc-candidate-preview-rotation.test.ts","ifc-candidate-preview-source.test.ts","ifc-preview-source-read-once.test.ts","ifc-local-placement.test.ts","ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-worker-deferred-edition-browser.test.ts","ifc-ceiling-offline-draft-browser.test.ts","ifc-offline-shell-browser.test.ts","ifc-textured-type-preview-cache-browser.test.ts","ifc-wall-authoring-browser.test.ts","ifc-slab-dimensions-history-browser.test.ts","ifc-geometry-numeric-noop-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts","ifc-author-source-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-worker-deferred-edition-browser.test.ts","ifc-textured-type-preview-cache-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r408",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:async()=>(await thinHeaderWorkerUpdates()).delta,
});
export {fingerprint};
if(import.meta.main)await run();
