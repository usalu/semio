/** 🚦 Stages qualified native IFC rotation and Type source demand. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r405-qualify.ts";
import {planar,combinedRotationDemandUpdates} from "./ifc-r405-combined.ts";

await publishFocusedIfcRelease({
 release:"r405",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:3,cases:[61,19,10],readUpdates:async()=>(await combinedRotationDemandUpdates()).updates,
 previousRun:"20270101T094802691Z-91140-ri8rtu",
 physicalTests:["ifc-solid-rotation-preview-browser.test.ts","ifc-solid-placement-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-texture-owned-preview-browser.test.ts"],
});
