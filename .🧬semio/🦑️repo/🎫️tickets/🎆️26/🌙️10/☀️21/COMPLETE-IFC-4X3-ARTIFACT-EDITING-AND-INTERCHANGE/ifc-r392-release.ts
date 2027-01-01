/** 🚦 Stages the qualified concave-face IFC editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r392-qualify.ts";
import {concaveFaceUpdates,planar} from "./ifc-r392-concave-face.ts";

await publishFocusedIfcRelease({
 release:"r392",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:1,cases:[16,5,2],readUpdates:concaveFaceUpdates,
 previousRun:"20270101T080520245Z-57309-tipisf",
 physicalTests:["ifc-concave-face-physical.test.ts","ifc-texture-pn-browser.test.ts"],
});
