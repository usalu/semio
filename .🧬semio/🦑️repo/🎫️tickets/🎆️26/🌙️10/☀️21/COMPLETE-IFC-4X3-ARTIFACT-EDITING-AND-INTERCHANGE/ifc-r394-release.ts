/** 🚦 Stages the qualified IFC voided planar BRep editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r394-qualify.ts";
import {voidedBrepUpdates,planar} from "./ifc-r394-voided-brep.ts";

await publishFocusedIfcRelease({
 release:"r394",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:5,cases:[26,6,3],readUpdates:voidedBrepUpdates,
 previousRun:"20270101T082757775Z-56143-0rak9y",
 physicalTests:["ifc-voided-planar-brep-browser.test.ts","ifc-inner-bound-physical.test.ts","ifc-texture-pn-browser.test.ts"],
});
