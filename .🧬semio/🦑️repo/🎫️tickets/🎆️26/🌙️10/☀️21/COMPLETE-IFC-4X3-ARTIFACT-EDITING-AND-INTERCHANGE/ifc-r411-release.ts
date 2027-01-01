/** 🚦 Prepares the verified pages release with the live shared source cut. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r411-qualify.ts";
import {planar,readScalarDraftPrevious,readScalarDraftUpdates} from "./ifc-r411-scalar-draft.ts";

await publishFocusedIfcRelease({
 release:"r411",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:3,cases:[73,26,14],
 previousRun:"20270101T105024243Z-34391-nh1a7v",readUpdates:readScalarDraftUpdates,readPrevious:readScalarDraftPrevious,
 physicalTests:["ifc-scalar-draft-browser.test.ts","ifc-snapshot-transfer-progress-browser.test.ts","ifc-offline-shell-browser.test.ts","ifc-worker-deferred-edition-browser.test.ts"],
});
