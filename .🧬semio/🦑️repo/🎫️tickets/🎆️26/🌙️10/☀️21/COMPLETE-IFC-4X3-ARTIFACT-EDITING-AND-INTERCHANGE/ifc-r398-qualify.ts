/** 🧾 Defines native and real-browser qualification for implicit native IFC planar bounds. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {implicitBoundsUpdates} from "./ifc-r398-implicit-planar-bounds.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r398r-auth");
export const pin="58d4d74845a832a8263f3fb1a973ddd52cc7f36166e0604d6d44d41bd264dae2";
export const prior="4dc8d07c80c8327f58f80bdcb8436bfd3136aa6d4a8f3408114b9c36fe31817f";
export const sourcePin="a5bfe3183d8dd68c00811cdeec5dd811a563bfb76b43e78ff7fd6f6931f8c710";
export const slices=[
 {engine:"native",files:["ifc-implicit-planar-bounds.test.ts","ifc-multi-item-body.test.ts","ifc-split-cap-tunnel.test.ts","ifc-bent-planar-edge.test.ts","ifc-planar-convex-solid.test.ts","ifc-voided-planar-brep.test.ts","ifc-inner-bound-shell-preview.test.ts","ifc-concave-face-shell-preview.test.ts","ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r398-implicit-planar-bounds-binding.ts"]},
 {engine:"chromium",files:["ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-inner-bound-browser-binding.ts","ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r398",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:implicitBoundsUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
