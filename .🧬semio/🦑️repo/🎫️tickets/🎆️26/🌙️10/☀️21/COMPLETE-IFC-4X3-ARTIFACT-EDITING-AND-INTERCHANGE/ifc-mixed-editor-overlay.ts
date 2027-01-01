/** 🧰 Composes the bounded mixed-repeat Canvas fallback over authenticated R370 source. */
import assert from "node:assert/strict";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const mixedRenderPath=resolve(dirname(appPath),"render.ts");
export const mixedTexturePath=resolve(dirname(appPath),"texture.ts");
const atlasFile=relative(dirname(appPath),resolve(import.meta.dirname,"ifc-mixed-repeat-atlas.ts")).replaceAll("\\","/");
const replace=(body:string,before:string,after:string)=>{
 assert.equal(body.split(before).length,2,before);
 return body.replace(before,()=>after);
};

/** 🧭 Retains native texture ownership, clipping, picking and painter order. */
export function mixedEditorUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
 const updates=new Map(base),beforeTexture=base.get(mixedTexturePath),beforeRender=base.get(mixedRenderPath);
 assert.ok(beforeTexture&&beforeRender,"Mixed preview requires both captured source modules");
 let texture=`import {buildMixedRepeatAtlas,type MixedRepeatAtlas} from "${atlasFile}";
`+beforeTexture;
 texture=replace(texture,"payload: IfcDirectTexturePayload, control: IfcIoControl): Promise<ViewTexture | undefined>","payload: IfcDirectTexturePayload, control: IfcIoControl, remainingBytes: number): Promise<ViewTexture | undefined>");
 texture=replace(texture,`  const mayRepeat = payload.repeatS && payload.repeatT;
  const lower = mayRepeat ? -64 : 0, upper = mayRepeat ? 64 : 1;
  let repeatBoth = payload.repeatBoth === true;`,`  const mayRepeat = payload.repeatS && payload.repeatT, mixed = payload.repeatS !== payload.repeatT;
  const lower = mayRepeat || mixed ? -64 : 0, upper = mayRepeat || mixed ? 64 : 1;
  let repeatBoth = payload.repeatBoth === true, escaped = false;
  let minU = Infinity,maxU = -Infinity,minV = Infinity,maxV = -Infinity;`);
 texture=replace(texture,`    repeatBoth ||= u < 0 || u > 1 || v < 0 || v > 1;
    corners.push([u * width, v * height]);`,`    escaped ||= u < 0 || u > 1 || v < 0 || v > 1;
    const x=u*width,y=v*height;
    if(mixed){minU=Math.min(minU,x);maxU=Math.max(maxU,x);minV=Math.min(minV,y);maxV=Math.max(maxV,y);}
    corners.push([x,y]);`);
 texture=replace(texture,`  const image = document.createElement("canvas");
  image.width = width;
  image.height = height;`,`  repeatBoth ||= mayRepeat && escaped;
  let atlas:MixedRepeatAtlas|undefined;
  if(mixed&&escaped){
    if(!(minU<maxU&&minV<maxV))return undefined;
    const work=buildMixedRepeatAtlas(payload.repeatS?"s":"t",{minU,maxU,minV,maxV},width,height,rgba,{signal:control.signal,maxTexels:Math.min(1_048_576,Math.floor(remainingBytes/4)),rows:16});
    for(;;){
      const step=work.next();
      if(step.done){atlas=step.value;break;}
      await ifcCheckpoint(control,"prototype-mixed-texture",step.value.completed,step.value.total);
    }
    if(!atlas)return undefined;
  }
  const image = document.createElement("canvas");
  image.width = atlas?.width??width;
  image.height = atlas?.height??height;`);
 texture=replace(texture,`  const pixels = context.createImageData(width, height);
  pixels.data.set(rgba);
  context.putImageData(pixels, 0, 0);
  return { image, corners, ...repeatBoth ? { repeatBoth: true as const } : {} };`,`  const pixels = context.createImageData(image.width,image.height);
  pixels.data.set(atlas?.rgba??rgba);
  context.putImageData(pixels, 0, 0);
  return { image, corners, ...atlas ? {mixed:{image,axis:atlas.axis,offsetU:atlas.offsetU,offsetV:atlas.offsetV}} : repeatBoth ? { repeatBoth: true as const } : {} };`);
 texture=replace(texture,`      const prepared = await prepareTexture(mesh, payload, control);
      if (prepared) result.textures.set(mesh, prepared);
      else unmatched = true;`,`      const prepared = await prepareTexture(mesh, payload, control, remainingBytes);
      if (prepared) {
        if(prepared.mixed)remainingBytes-=prepared.image.width*prepared.image.height*4;
        result.textures.set(mesh, prepared);
      }else unmatched = true;`);
 let render=`import {paintMixedRepeatAtlas,type MixedAtlasPattern} from "${atlasFile}";
`+beforeRender;
 render=replace(render,"repeatBoth?: true };","repeatBoth?: true; mixed?:MixedAtlasPattern };");
 render=replace(render,`  context.imageSmoothingEnabled = false;
  if(pattern){`,`  context.imageSmoothingEnabled = false;
  if(texture.mixed){
    try{
      return paintMixedRepeatAtlas(context,texture.mixed,{minU:Math.min(u0,u1,u2),maxU:Math.max(u0,u1,u2),minV:Math.min(v0,v1,v2),maxV:Math.max(v0,v1,v2)});
    }finally{context.restore();}
  }
  if(pattern){`);
 updates.set(mixedTexturePath,texture);updates.set(mixedRenderPath,render);
 return updates;
}

if(import.meta.main){
 const base=captureR372Predecessor(readR372Ordinary);
 assert.ok(base,"Installed R370 source is changed or incomplete");
 const directory=dirname(appPath);
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-mixed-repeat-atlas",
  updates:mixedEditorUpdates(base),plan:[],planFile:"ifc-standalone-r373-plan.json",
 });
}
