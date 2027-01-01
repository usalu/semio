/** 🚦 Stages the qualified coplanar IFC editor release. */
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r389-qualify.ts";
import {coplanarSolidUpdates,planar} from "./ifc-r389-coplanar-solid.ts";
import {dirname} from "node:path";

await publishFocusedIfcRelease({
 release:"r389",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:1,cases:[7,3,1],readUpdates:coplanarSolidUpdates,
 previousRun:"20270101T072948446Z-69469-4t87wl",
 physicalTests:["ifc-coplanar-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
