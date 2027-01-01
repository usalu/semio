/** 🌐 Admits signed finite UVs for the existing verified two-axis repeat painter. */
import assert from "node:assert/strict";
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";

const texturePath=resolve(dirname(appPath),"texture.ts");

/** 🧭 Retains exact unwrapped triangle coordinates within the bounded repeat domain. */
export function signedTexturePreviewUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
 const updates=new Map(base);
 let texture=updates.get(texturePath);
 assert.ok(texture);
 const replace=(before:string,after:string)=>{
  assert.equal(texture!.split(before).length,2,before);
  texture=texture!.replace(before,()=>after);
 };
 replace("  const extent = payload.repeatBoth ? 64 : 1;",
  "  const mayRepeat = payload.repeatS && payload.repeatT;\n  const lower = mayRepeat ? -64 : 0, upper = mayRepeat ? 64 : 1;\n  let repeatBoth = payload.repeatBoth === true;");
 replace("u < 0 || u > extent || v < 0 || v > extent", "u < lower || u > upper || v < lower || v > upper");
 replace("    corners.push([u * width, v * height]);",
  "    repeatBoth ||= u < 0 || u > 1 || v < 0 || v > 1;\n    corners.push([u * width, v * height]);");
 replace("...payload.repeatBoth ? { repeatBoth: true as const } : {}", "...repeatBoth ? { repeatBoth: true as const } : {}");
 updates.set(texturePath,texture);
 return updates;
}
