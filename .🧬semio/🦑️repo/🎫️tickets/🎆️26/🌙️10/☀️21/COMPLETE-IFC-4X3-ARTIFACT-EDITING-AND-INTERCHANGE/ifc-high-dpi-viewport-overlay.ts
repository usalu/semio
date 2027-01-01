/** 📦 Composes the high-DPI viewport over the exact orientation-aware standalone candidate. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {oneSidedTextureUpdates} from "./ifc-one-sided-texture-overlay.ts";
import {mixedRenderPath} from "./ifc-mixed-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const destinations={
 "ifc-viewport-tiles.ts":"viewport-tiles.ts",
 "ifc-tiled-repeat-preview.ts":"viewport-tiled-preview.ts",
 "ifc-mixed-gpu-face-plan.ts":"viewport-face-plan.ts",
 "ifc-mixed-gpu-frame.ts":"viewport-webgl-raster.ts",
 "ifc-cpu-face-pass.ts":"viewport-software-raster.ts",
 "ifc-repeat-cpu-preview.ts":"viewport-repeat-preview.ts",
} as const;
const relocate=(source:string)=>source.replace(/^(import .*? from )"\.\/([a-z0-9-]+[.]ts)";/gmu,(line,head,reference:string)=>{
 const to=destinations[reference as keyof typeof destinations];
 return to?head+'"./'+to+'";':line;
});
export function highDpiTextureUpdates(...args:Parameters<typeof oneSidedTextureUpdates>){
 const updates=oneSidedTextureUpdates(...args);
const scene=updates.get(mixedRenderPath)!;
assert.equal(scene.split("paintRepeatPreview").length,3);
updates.set(mixedRenderPath,scene.replaceAll("paintRepeatPreview","paintTiledRepeatPreview").replace("./viewport-repeat-preview.ts","./viewport-tiled-preview.ts"));
for(const name of ["ifc-viewport-tiles.ts","ifc-tiled-repeat-preview.ts"] as const){
 const target=resolve(directory,destinations[name]);
 assert.ok(Buffer.byteLength(target)<=256);
 updates.set(target,relocate(readFileSync(resolve(import.meta.dirname,name),"utf8")));
}
 return updates;
}
if(import.meta.main)await standaloneReleaseCommand({
 app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-high-dpi-viewport",
 updates:highDpiTextureUpdates(captureInstalledR372().installed),plan:[],planFile:"ifc-standalone-r375-plan.json",
});
