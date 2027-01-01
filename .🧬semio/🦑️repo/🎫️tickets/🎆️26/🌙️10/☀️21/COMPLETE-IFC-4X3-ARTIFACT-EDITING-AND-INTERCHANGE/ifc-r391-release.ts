/** 🚦 Stages the qualified reentrant planar IFC editor release. */
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r391-qualify.ts";
import {geometry} from "./ifc-r390-exact-input.ts";
import {reentrantSolidUpdates} from "./ifc-r391-reentrant-solid.ts";

await publishFocusedIfcRelease({
 release:"r391",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry,sourceFiles:2,cases:[13,5,2],readUpdates:reentrantSolidUpdates,
 previousRun:"20270101T074734972Z-77112-pfkbn3",
 physicalTests:["ifc-reentrant-shell-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
