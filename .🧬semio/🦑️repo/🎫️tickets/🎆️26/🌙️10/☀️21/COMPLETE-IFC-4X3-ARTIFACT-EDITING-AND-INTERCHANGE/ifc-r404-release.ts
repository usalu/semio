/** 🚦 Stages the qualified private IFC placement rotation release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r404-qualify.ts";
import {planar,rotationSourceUpdates} from "./ifc-r404-rotation-source.ts";

await publishFocusedIfcRelease({
 release:"r404",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:1,cases:[59,16,10],readUpdates:async()=>(await rotationSourceUpdates()).delta,
 previousRun:"r403-publication-receipt-pending",
 physicalTests:["ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-texture-owned-preview-browser.test.ts"],
});
