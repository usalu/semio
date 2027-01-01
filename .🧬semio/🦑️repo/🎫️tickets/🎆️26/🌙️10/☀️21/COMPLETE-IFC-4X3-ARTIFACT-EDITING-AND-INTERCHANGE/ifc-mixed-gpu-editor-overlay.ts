/** 🧰 Composes the mixed-wrap WebGL2 painter over the exact standalone source cut. */
import assert from "node:assert/strict";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {mixedEditorUpdates,mixedRenderPath,mixedTexturePath} from "./ifc-mixed-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export function mixedGpuEditorUpdates(source:ReadonlyMap<string,string>):Map<string,string>{
 const updates=mixedEditorUpdates(source),render=updates.get(mixedRenderPath)!;
 const name=relative(dirname(appPath),resolve(import.meta.dirname,"ifc-mixed-gpu-preview.ts")).replaceAll("\\","/");
 const residency=relative(dirname(appPath),resolve(import.meta.dirname,"ifc-gpu-texture-residency.ts")).replaceAll("\\","/");
 const texture=updates.get(mixedTexturePath)!,created="  context.putImageData(pixels, 0, 0);";
 assert.equal(texture.split(created).length,2);
 updates.set(mixedTexturePath,`import {markOwnedViewportTexture} from "${residency}";\n`+texture.replace(created,()=>created+"\n  markOwnedViewportTexture(image);"));
 const marker=`  const stroke = wireframe ? "#8eaebd" : "#213b4d";`;
 assert.equal(render.split(marker).length,2);
 const hook=`  if(yield* paintMixedGpuPreview(context,faces,{pixelRatio,selected,wireframe,surfaceEdges},pickIndex))return faces;
`;
 updates.set(mixedRenderPath,`import {paintMixedGpuPreview} from "${name}";
`+render.replace(marker,()=>hook+marker));
 return updates;
}

if(import.meta.main){
 const base=captureR372Predecessor(readR372Ordinary),directory=dirname(appPath);
 assert.ok(base,"Installed R370 source is changed or incomplete");
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-mixed-repeat-gpu",
  updates:mixedGpuEditorUpdates(base),plan:[],planFile:"ifc-standalone-r373-plan.json",
 });
}
