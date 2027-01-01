/** 🚦 Stages the qualified multi-item native IFC editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r397-qualify.ts";
import {multiBodyUpdates,planar} from "./ifc-r397-multi-item-body.ts";

await publishFocusedIfcRelease({
 release:"r397",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:2,cases:[38,9,6],readUpdates:multiBodyUpdates,
 previousRun:"20270101T084352227Z-99523-5lp0h0",
 physicalTests:["ifc-multi-item-body-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
