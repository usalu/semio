/** 🚦 Stages the qualified larger native IFC source editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r401-qualify.ts";
import {largerSolidReleaseUpdates,planar} from "./ifc-r401-larger-solid-source.ts";

await publishFocusedIfcRelease({
 release:"r401",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:8,cases:[48,11,8],readUpdates:largerSolidReleaseUpdates,
 previousRun:"r400-publication-receipt-pending",
 physicalTests:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
