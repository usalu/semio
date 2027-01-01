/** 🧾 Defines native and real-browser qualification for reentrant IFC previews. */
import {resolve} from "node:path";
import {createIfcFocusedQualification} from "./ifc-focused-qualification.ts";
import {reentrantSolidUpdates} from "./ifc-r391-reentrant-solid.ts";

export const candidate=resolve(import.meta.dirname,"🗑️generated/r391-auth");
export const pin="2950ba188f3af347a5dcd83eb2af6c954bcd07ae70ce28e0ded02a785361191b";
export const prior="1e4d10a8f63b148edf1ad84b67005982ae8cb15bd103b8eaf09922f3f65ba034";
export const sourcePin="7ac1b17f68d9d2533bfb860f31322fd52e7c97275f9b41599ba4ca889f8d1a2d";
export const slices=[
 {engine:"native",files:["ifc-reentrant-shell-preview.test.ts","ifc-solid-source-once.test.ts","ifc-coplanar-solid-preview.test.ts","ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r391-reentrant-solid-binding.ts"]},
 {engine:"chromium",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts","ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:["ifc-exact-spline-box-browser-binding.ts"]},
 {engine:"webkit",files:["ifc-reentrant-shell-preview-browser.test.ts","ifc-coplanar-solid-preview-browser.test.ts"],preloads:["ifc-r389-planar-webkit-binding.ts"]},
] as const;
const {fingerprint,run}=createIfcFocusedQualification({
 release:"r391",program:import.meta.path,candidate,pin,prior,sourcePin,slices,readUpdates:reentrantSolidUpdates,
});
export {fingerprint};
if(import.meta.main)await run();
