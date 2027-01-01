/** 🚦 Stages qualified bounded Type texture reuse. */
import {dirname} from "node:path";
import {publishFocusedIfcRelease} from "./ifc-focused-release.ts";
import {candidate,fingerprint,pin,prior,slices,sourcePin} from "./ifc-r406-qualify.ts";
import {planar,texturedTypeCacheUpdates} from "./ifc-r406-textured-type-cache.ts";

await publishFocusedIfcRelease({
 release:"r406",candidate,fingerprint,pin,prior,slices,sourcePin,
 geometry:dirname(planar),sourceFiles:2,cases:[62,20,11],readUpdates:async()=>(await texturedTypeCacheUpdates()).delta,
 previousRun:"20270101T101402251Z-1914-670j1n",
 physicalTests:["ifc-textured-type-preview-cache-browser.test.ts","ifc-solid-rotation-preview-browser.test.ts","ifc-larger-solid-source-browser.test.ts","ifc-texture-owned-preview-browser.test.ts"],
});
