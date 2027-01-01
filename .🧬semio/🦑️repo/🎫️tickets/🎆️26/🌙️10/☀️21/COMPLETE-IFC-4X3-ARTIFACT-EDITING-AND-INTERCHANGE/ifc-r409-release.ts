/** 🚦 Stages the qualified guarded IFC worker flow. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r409-qualify.ts";
import {planar,guardedEditionWorkerUpdates} from "./ifc-r409-guarded-edition-worker.ts";

await publishFocusedIfcRelease({
 release:"r409",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:2,cases:[65,24,12],readUpdates:async()=>(await guardedEditionWorkerUpdates()).delta,
 previousRun:"20270101T102754269Z-87396-dhpd2o",
 physicalTests:["ifc-worker-deferred-edition-browser.test.ts","ifc-ceiling-offline-draft-browser.test.ts","ifc-textured-type-preview-cache-browser.test.ts"],
});
