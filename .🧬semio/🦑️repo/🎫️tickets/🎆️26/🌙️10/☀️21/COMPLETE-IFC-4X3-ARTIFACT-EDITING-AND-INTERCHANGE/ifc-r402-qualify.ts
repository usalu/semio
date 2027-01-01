/** 🧾 Defines native and real-browser qualification for larger native IFC bodies and shared ownership. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {largerBodyReleaseUpdates} from "./ifc-r402-combined.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r402-auth");
export const pin="844867b92ee0a7eb05bb9e8f49d493e45f64ae891d341024e223af378ac2b1ec";
export const prior="607c43a1de252fb74bd0ec2bd0a2a5b6e581be7435f4e02c6f1142979d918ece";
export const sourcePin="23d7df4e7fd21d4049aa2faf88cfe98b3a05f11372378ab88acef42ae63ea021";
export const slices=[
 {engine:"native",files:["ifc-body-owner-index.test.ts","ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r402-body-owner-index-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r402",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:largerBodyReleaseUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
