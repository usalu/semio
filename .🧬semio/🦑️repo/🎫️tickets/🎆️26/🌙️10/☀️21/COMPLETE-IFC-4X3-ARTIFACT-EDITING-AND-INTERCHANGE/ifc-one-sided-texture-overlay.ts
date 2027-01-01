/** 🌓 Compiles orientation-aware IFC textures over the exact R373 viewport candidate. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {mixedRenderPath,mixedTexturePath} from "./ifc-mixed-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath),compose=resolve(directory,"../🚪️io/texture-compose.ts"),sideModule=resolve(directory,"viewport-texture-side.ts");
function once(source:string,before:string,after:string){
 assert.equal(source.split(before).length,2,before);
 return source.replace(before,()=>after);
}

/** 🎨 Carries direct authored style sides from source resolution through every viewport painter. */
export function oneSidedTextureUpdates(installed:ReadonlyMap<string,string>,viewport=portableRepeatViewport(installed).updates){
 const updates=new Map(viewport);
 const helper=readFileSync(resolve(import.meta.dirname,"ifc-texture-side.ts"),"utf8");
 assert.ok(sideModule.length<=256&&Buffer.byteLength(sideModule)<=256);
 updates.set(sideModule,helper);

 let composition=installed.get(compose)!;
 composition=once(composition,"positionIndices:number[];repeatBoth?:true","positionIndices:number[];repeatBoth?:true;surfaceSide?:\"positive\"|\"negative\"");
 composition=once(composition,"Compose only one direct both-sided DIFFUSE texture with no texture transform.","Compose one direct textured surface using its authored side and no inferred transform.");
 composition=once(composition,'side?.kind!=="enum"||side.value!=="BOTH"', 'side?.kind!=="enum"||!["BOTH","POSITIVE","NEGATIVE"].includes(side.value)');
 composition=once(composition,'if(surface.args[1]?.kind!=="enum"||surface.args[1].value!=="BOTH")throw new IfcStepError("texture.binding","A both-sided surface style is required");','const side=surface.args[1];if(side?.kind!=="enum"||!["BOTH","POSITIVE","NEGATIVE"].includes(side.value))throw new IfcStepError("texture.binding","A declared surface style side is required");const surfaceSide=side.value==="POSITIVE"?"positive":side.value==="NEGATIVE"?"negative":undefined;');
 composition=once(composition,"positionIndices:uv.artifact.positionIndices,...authoredScale","positionIndices:uv.artifact.positionIndices,...(surfaceSide?{surfaceSide}:{}),...authoredScale");
 updates.set(compose,composition);

 let texture='import {textureCornerWinding} from "./viewport-texture-side.ts";\n'+updates.get(mixedTexturePath)!;
 texture=once(texture,"cornerUV.length !== mesh.indices.length || positionIndices.length !== mesh.indices.length","cornerUV.length !== mesh.indices.length || positionIndices.length !== mesh.indices.length || cornerUV.length % 3 !== 0");
 texture=once(texture,"  for (let index = 0; index < cornerUV.length; index++) {","  let winding = 3, reverse = false;\n  for (let index = 0; index < cornerUV.length; index++) {");
 texture=once(texture,"    const [u, v] = cornerUV[index]!;\n    if (positionIndices[index] !== mesh.indices[index] || !Number.isFinite(u)","    const corner=index%3;\n    if(corner===0){const match=textureCornerWinding(positionIndices,mesh.indices,index);winding&=match;if(!winding)return;reverse=match===2;}\n    const [u, v] = cornerUV[reverse&&corner?index+3-2*corner:index]!;\n    if (!Number.isFinite(u)");
 texture=once(texture,"return { image, corners, ...atlas", "return { image, corners, ...(payload.surfaceSide?{surfaceSide:payload.surfaceSide}:{}), ...atlas");
 updates.set(mixedTexturePath,texture);

 let render='import {textureFaceVisible,type TextureSide} from "./viewport-texture-side.ts";\n'+updates.get(mixedRenderPath)!;
 render=once(render,"mixed?:MixedAtlasPattern };","mixed?:MixedAtlasPattern; surfaceSide?:TextureSide };");
 render=once(render,"    const texture = wireframe ? undefined : textures?.get(mesh);","    const mappedTexture = wireframe ? undefined : textures?.get(mesh);");
 render=once(render,"      const a = vertices[ia]!, b = vertices[ib]!, c = vertices[ic]!;","      const a = vertices[ia]!, b = vertices[ib]!, c = vertices[ic]!;\n      const texture = textureFaceVisible(mappedTexture?.surfaceSide,a,b,c)?mappedTexture:undefined;");
 updates.set(mixedRenderPath,render);
 for(const path of updates.keys())assert.ok(!relative(process.cwd(),path).startsWith(".."));
 return updates;
}

if(import.meta.main){
 const {installed}=captureInstalledR372();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-one-sided-textures",
  updates:oneSidedTextureUpdates(installed),plan:[],planFile:"ifc-standalone-r374-plan.json",
 });
}
