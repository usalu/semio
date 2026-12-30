import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve,relative,sep} from "node:path";
import {pins,snapAppSource,snapHtmlSource,snapRenderSource} from "./ifc-measure-snap-overlay.ts";
import {previewPngApp,previewPngHtml} from "./ifc-preview-png-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const updates=new Map<string,string>();
const sources=[
  ["app.ts","fa0a190e1aaaef491763010e597f6b94db0087e8d80ac7956dc5dc49f39eedca",(s:string)=>previewPngApp(snapAppSource(s))],
  ["index.html","f012e41ab585fa4dd64b7085bb39794cb9b1bd0cdf61c632780da22989403f77",(s:string)=>previewPngHtml(snapHtmlSource(s))],
  ["render.ts","02d77d083371fc0c8ae452f4ceadd980121a00b63e1d714fd8a534feea51aacf",snapRenderSource],
] as const;
export const plan=sources.map(([name,after,transform])=>{
  const path=join(prototype,name),original=readFileSync(path,"utf8"),before=pins.get(path);
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-preview-capture-and-snap",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
