/** 🧰 Composes the exact software-repeat fallback with the accelerated standalone editor. */
import assert from "node:assert/strict";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {mixedRenderPath} from "./ifc-mixed-editor-overlay.ts";
import {mixedGpuEditorUpdates} from "./ifc-mixed-gpu-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

/** 🎨 Uses the same prepared geometry for GPU, exact CPU and ordinary Canvas. */
export function repeatCpuEditorUpdates(source:ReadonlyMap<string,string>):Map<string,string>{
 const updates=mixedGpuEditorUpdates(source),render=updates.get(mixedRenderPath)!;
 const name=relative(dirname(appPath),resolve(import.meta.dirname,"ifc-repeat-cpu-preview.ts")).replaceAll("\\","/");
 const marker=`  if(yield* paintMixedGpuPreview(context,faces,{pixelRatio,selected,wireframe,surfaceEdges},pickIndex))return faces;
`;
 assert.equal(render.split(marker).length,2);
 const hook=`  if(yield* paintRepeatPreview(context,faces,{pixelRatio,selected,wireframe,surfaceEdges},pickIndex))return faces;
`;
 const original=render.replace(/^import \{paintMixedGpuPreview\}[^\n]*\n/u, "");
 const app=updates.get(appPath)!;
 const sync="  if (!pickIndex) {\n    try {";
 assert.equal(app.split(sync).length,2);
 updates.set(appPath,app.replace(sync,()=>`  const repeating=Array.from(view.textures?.values()??[]).some(texture=>texture.repeatBoth||texture.mixed);\n  if (!pickIndex&&!repeating) {\n    try {`));
 updates.set(mixedRenderPath,`import {paintRepeatPreview} from "${name}";
`+original.replace(marker,()=>hook));
 return updates;
}

if(import.meta.main){
 const {installed:base}=captureInstalledR372(),directory=dirname(appPath);
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-repeat-cpu",
  updates:repeatCpuEditorUpdates(base),plan:[],planFile:"ifc-standalone-r373-plan.json",
 });
}
