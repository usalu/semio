/** 📐 Stages native radius and height authoring for privately owned round columns. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,extrusion,extrusionSource,index,indexSource,pins} from "./ifc-round-radius-overlay.ts";
import {compareNativeGeometryDraft} from "./ifc-geometry-numeric-noop-overlay.ts";

const root=dirname(app);
export {app};
export const html=index,build=join(root,"build.ts");
export const scope="ifc-standalone-round-column-radius";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=[
  [app,appSource,"94fd0be0e75deec9580cb10e617354654786f106fb3282ef3d2d047a88212094"],
  [extrusion,extrusionSource,"a45e69c41bb5a5e4985bd692572f4f6bd7ef2a2f13057d9c1b1f75d982a9662e"],
  [index,indexSource,"57dc51c27215320dbecfdaf08f2f20e1fd9f67b57702a35c15ead76dad0aba6e"],
] as const;
export const updates=new Map<string,string>();
export const plan=owner.map(([path,transform,expected])=>{
  const source=readFileSync(path,"utf8");
  const before=hash(source);
  assert.equal(before,pins.get(path));
  const radiusCandidate=transform(source);
  assert.equal(hash(radiusCandidate),expected);
  const updated=path===app?compareNativeGeometryDraft(radiusCandidate):radiusCandidate;
  const after=hash(updated);
  if(path===app) assert.equal(after,"ed015bf45ee2ad09438bbaec35971f4950abce8688cb25b5a9bf99f38108403a");
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
