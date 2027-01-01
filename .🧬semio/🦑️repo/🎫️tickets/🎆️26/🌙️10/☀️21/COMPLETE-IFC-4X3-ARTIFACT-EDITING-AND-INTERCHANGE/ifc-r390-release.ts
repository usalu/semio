/** 🚦 Stages the qualified shared certificate-input IFC editor. */
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r390-qualify.ts";
import {exactSolidUpdates,geometry} from "./ifc-r390-exact-input.ts";

await publishFocusedIfcRelease({
 release:"r390",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry,sourceFiles:4,cases:[9,4,1],readUpdates:exactSolidUpdates,
 previousRun:"20270101T073851792Z-21778-wrbl6q",
 physicalTests:["ifc-coplanar-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],
});
