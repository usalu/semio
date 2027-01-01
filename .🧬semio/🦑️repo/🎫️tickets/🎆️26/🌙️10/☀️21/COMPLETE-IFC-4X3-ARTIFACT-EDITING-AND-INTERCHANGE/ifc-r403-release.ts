/** 🚦 Stages the qualified exact IFC solid placement preview release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r403-qualify.ts";
import {planar,previewReadUpdates} from "./ifc-r403-preview-read-once.ts";

await publishFocusedIfcRelease({
 release:"r403",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:3,cases:[58,15,9],readUpdates:async()=>(await previewReadUpdates()).delta,
 previousRun:"20270101T092409911Z-87567-55de1q",
 physicalTests:["ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-placement-browser.test.ts","ifc-texture-owned-preview-browser.test.ts"],
});
