/** 🚦 Stages the qualified combined planar IFC editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r396-qualify.ts";
import {combinedUpdates,planar} from "./ifc-r396-combined.ts";

await publishFocusedIfcRelease({
 release:"r396",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:6,cases:[34,8,5],readUpdates:combinedUpdates,
 previousRun:"20270101T082757775Z-56143-0rak9y",
 physicalTests:["ifc-voided-planar-brep-browser.test.ts","ifc-bent-planar-edge-browser.test.ts","ifc-split-cap-tunnel-browser.test.ts","ifc-inner-bound-physical.test.ts","ifc-texture-pn-browser.test.ts"],
});
