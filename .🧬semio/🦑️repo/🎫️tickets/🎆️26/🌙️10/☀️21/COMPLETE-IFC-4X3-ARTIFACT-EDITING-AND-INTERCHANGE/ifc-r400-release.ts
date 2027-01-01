/** 🚦 Stages the qualified single-scan native IFC editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r400-qualify.ts";
import {onePassSolidUpdates,planar} from "./ifc-r400-combined.ts";

await publishFocusedIfcRelease({
 release:"r400",journalRevision:2,candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:6,cases:[45,10,7],readUpdates:onePassSolidUpdates,
 previousRun:"20270101T090058263Z-67972-osc6lk",
 physicalTests:["ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
