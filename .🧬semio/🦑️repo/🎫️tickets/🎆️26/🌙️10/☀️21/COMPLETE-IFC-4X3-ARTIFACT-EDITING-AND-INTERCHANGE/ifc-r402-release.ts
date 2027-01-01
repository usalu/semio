/** 🚦 Stages the qualified larger native IFC bodies editor release. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r402-qualify.ts";
import {largerBodyReleaseUpdates,planar} from "./ifc-r402-combined.ts";

await publishFocusedIfcRelease({
 release:"r402",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:8,cases:[49,11,8],readUpdates:largerBodyReleaseUpdates,
 previousRun:"20270101T092024791Z-62623-nbk09a",
 physicalTests:["ifc-larger-solid-source-browser.test.ts","ifc-implicit-planar-bounds-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
