/** 🚦 Stages qualified native IFC transfer progress and its offline editor regression. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r410-qualify.ts";
import {planar,snapshotTransferProgressUpdates} from "./ifc-r410-snapshot-transfer-progress.ts";

await publishFocusedIfcRelease({
 release:"r410",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:3,cases:[66,25,13],
 previousRun:"20270101T103716639Z-51756-hvqohy",readUpdates:async()=>(await snapshotTransferProgressUpdates()).delta,
 physicalTests:["ifc-snapshot-transfer-progress-browser.test.ts","ifc-offline-shell-browser.test.ts","ifc-worker-deferred-edition-browser.test.ts"],
});
