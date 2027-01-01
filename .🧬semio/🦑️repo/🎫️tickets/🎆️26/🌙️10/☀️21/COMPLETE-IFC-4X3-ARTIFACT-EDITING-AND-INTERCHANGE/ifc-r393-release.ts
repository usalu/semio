/** 🚦 Stages the qualified IFC inner-bound editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r393-qualify.ts";
import {innerBoundUpdates,planar} from "./ifc-r393-inner-bound.ts";

await publishFocusedIfcRelease({
 release:"r393",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:1,cases:[19,5,2],readUpdates:innerBoundUpdates,
 previousRun:"20270101T080944455Z-90537-gqbd6g",
 physicalTests:["ifc-inner-bound-physical.test.ts","ifc-texture-pn-browser.test.ts"],
});
