/** 🚦 Stages the qualified implicit planar IFC editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r398-qualify.ts";
import {implicitBoundsUpdates,planar} from "./ifc-r398-implicit-planar-bounds.ts";

await publishFocusedIfcRelease({
 release:"r398",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:1,cases:[42,10,7],readUpdates:implicitBoundsUpdates,
 previousRun:"20270101T085239861Z-89580-zfdngy",
 physicalTests:["ifc-implicit-planar-bounds-browser.test.ts","ifc-multi-item-body-browser.test.ts","ifc-voided-planar-brep-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
