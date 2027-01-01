/** 🚦 Stages the qualified small IFC edition header worker. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r408-qualify.ts";
import {planar,thinHeaderWorkerUpdates} from "./ifc-r408-thin-header-worker.ts";

await publishFocusedIfcRelease({
 release:"r408",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:2,cases:[65,24,12],readUpdates:async()=>(await thinHeaderWorkerUpdates()).delta,
 previousRun:"r406-publication-receipt-pending",
 physicalTests:["ifc-worker-deferred-edition-browser.test.ts","ifc-ceiling-offline-draft-browser.test.ts","ifc-textured-type-preview-cache-browser.test.ts"],
});
