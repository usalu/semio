/** 🖼️ Builds a virtual orthographic renderer with bounded two-axis texture repeat. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname,resolve } from "node:path";

const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const renderSourcePath=resolve(prototype,"render.ts");

/** 🎨 Retains the existing unclipped-unit image draw and adds a clipped repeat draw. */
export function textureRepeatRendererSource():string{
 let source=readFileSync(renderSourcePath,"utf8");
 assert.equal(createHash("sha256").update(source).digest("hex"),"ab4c832fc79bd34e31f5cb3483959485f97c95033931e3a59dd1a5081b5cdced");
 const replace=(before:string,after:string)=>{
  assert.equal(source.split(before).length,2,before);
  source=source.replace(before,()=>after);
 };
 replace("image: HTMLCanvasElement; corners: Texel[]","image: HTMLCanvasElement; corners: Texel[]; repeatBoth?: true");
 replace("function paintTexture(context:",`const repeatPatterns=new WeakMap<ViewTexture,WeakMap<CanvasRenderingContext2D,CanvasPattern>>();
function repeatPattern(context:CanvasRenderingContext2D,texture:ViewTexture):CanvasPattern|undefined {
 let contexts=repeatPatterns.get(texture);
 if(!contexts){contexts=new WeakMap();repeatPatterns.set(texture,contexts);}
 const existing=contexts.get(context);
 if(existing)return existing;
 const pattern=context.createPattern(texture.image,"repeat");
 if(pattern){contexts.set(context,pattern);return pattern;}
}
export function paintTexture(context:`);
 replace("  context.save();\n  context.clip();\n  context.setTransform(x, y, s, t, a[0] - x * u0 - s * v0, a[1] - y * u0 - t * v0);",
 `  const offsetX=a[0]-x*u0-s*v0,offsetY=a[1]-y*u0-t*v0;
  if(![x,y,s,t,offsetX,offsetY].every(Number.isFinite))return false;
  const pattern=texture.repeatBoth?repeatPattern(context,texture):undefined;
  if(texture.repeatBoth&&!pattern)return false;
  context.save();
  context.clip();
  context.setTransform(x,y,s,t,offsetX,offsetY);`);
 replace("  context.drawImage(texture.image, 0, 0);",`  if(pattern){
    const lowU=Math.min(u0,u1,u2),lowV=Math.min(v0,v1,v2);
    context.fillStyle=pattern;
    context.fillRect(lowU,lowV,Math.max(u0,u1,u2)-lowU,Math.max(v0,v1,v2)-lowV);
  }else context.drawImage(texture.image,0,0);`);
 return source;
}

/** 🌐 Supplies a browser bundle of the actual virtual paint method for a focused pixel journey. */
export async function buildTextureRepeatExperiment(){
 const result=await Bun.build({entrypoints:[renderSourcePath],target:"browser",format:"esm",plugins:[{
  name:"ifc-repeat-texture-render",setup(builder){
   builder.onLoad({filter:/[/\\]render[.]ts$/u},({path})=>{
    if(path!==renderSourcePath)return undefined;
    return {contents:textureRepeatRendererSource(),loader:"ts",resolveDir:dirname(path)};
   });
  }
 }]});
 assert.equal(result.success,true,result.logs.map(log=>log.message).join("\n"));
 assert.equal(result.outputs.length,1);
 return result.outputs[0]!;
}
