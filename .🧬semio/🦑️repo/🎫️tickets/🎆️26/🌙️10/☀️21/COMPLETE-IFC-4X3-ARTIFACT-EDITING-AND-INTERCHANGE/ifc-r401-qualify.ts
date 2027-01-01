/** 🧾 Defines native and real-browser qualification for larger native IFC solid sources. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {largerSolidReleaseUpdates} from "./ifc-r401-larger-solid-source.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r401-auth");
export const pin="ac66a4e76c24f2290d7c526ad32bfb20d1950759870744bac88573446f69ebe8";
export const prior="607c43a1de252fb74bd0ec2bd0a2a5b6e581be7435f4e02c6f1142979d918ece";
export const sourcePin="066363f465ec0f23c925680e2569dba3728637a6eff35ce51fc00dbc4f118077";
export const slices=[
 {engine:"native",files:["ifc-larger-solid-source.test.ts","ifc-solid-exact-literals.test.ts","ifc-single-pass-solid-source.test.ts","ifc-grid-collinear.test.ts","ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r401-larger-solid-source-binding.ts","ifc-single-pass-source-journey-binding.ts"]},
 {engine:"chromium",files:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r401",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:largerSolidReleaseUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
