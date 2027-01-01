/** 🚦 Stages qualified demand-loaded earlier IFC workers. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r407-qualify.ts";
import {planar,deferredEditionWorkerUpdates} from "./ifc-r407-deferred-edition-worker.ts";

await publishFocusedIfcRelease({
 release:"r407",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:2,cases:[63,24,12],readUpdates:async()=>(await deferredEditionWorkerUpdates()).delta,
 previousRun:"r406-publication-receipt-pending",
 physicalTests:["ifc-worker-deferred-edition-browser.test.ts","ifc-ceiling-offline-draft-browser.test.ts","ifc-textured-type-preview-cache-browser.test.ts"],
});
