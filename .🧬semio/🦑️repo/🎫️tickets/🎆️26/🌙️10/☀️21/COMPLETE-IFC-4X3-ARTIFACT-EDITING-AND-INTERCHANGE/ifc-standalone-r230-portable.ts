/** 🏛️ Stages private hollow IFC column height editing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,extrusion,extrusionSource,pins} from "./ifc-hollow-height-overlay.ts";
const root=dirname(app);
export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-hollow-column-height";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=[
  [app,appSource,"df32a64d8447854aedc5613e38ed9d33e2ad22cf519ae7aa15a8fccbe3a15f27"],
  [extrusion,extrusionSource,"36e8fb3f85ef4ba2e59e074d3461dbd3e1c5766a20e63e153183c284590cd7e3"],
] as const;
export const updates=new Map<string,string>();
export const plan=owner.map(([path,transform,expected])=>{
  const source=readFileSync(path,"utf8");
  const before=hash(source);
  assert.equal(before,pins.get(path));
  const updated=transform(source);
  const after=hash(updated);
  assert.equal(after,expected);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
