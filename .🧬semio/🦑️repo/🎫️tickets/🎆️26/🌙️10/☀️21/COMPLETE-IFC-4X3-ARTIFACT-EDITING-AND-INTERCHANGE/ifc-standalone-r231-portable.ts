/** 📐 Stages read-only IFC4 real-value inspection. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {files,realUpdates} from "./ifc4-real-binary64-overlay.ts";
const root=dirname(files.panel);
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc4-real-inspection";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=realUpdates();
const pins=new Map([
  [files.query,"2b881451664d78383c2b13d251f2c752dc1e7c865d18063b1b0305c83e126e92"],
  [files.panel,"a888295a17bc8936ce72670ffd7d5fa5329b6ff32f4964cda623fcea1fde2b8d"],
]);
export const plan=[...updates].map(([path,updated])=>{
  const after=hash(updated);
  assert.equal(after,pins.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before:hash(readFileSync(path)),after,bytes:Buffer.byteLength(updated)};
});
