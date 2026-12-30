/** 📏 Stages private upright circular IFC column height editing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,extrusion,extrusionSource,pins} from "./ifc-round-column-overlay.ts";

const prototype=dirname(app);
export {app};
export const html=join(prototype,"index.html"),build=join(prototype,"build.ts");
export const scope="ifc-standalone-round-column-height";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=[
  [app,appSource,"8adf3dc5637e817f1430fe307b5e0d20aa6b2225d8a1f3e64fbe634a0d27fd01"],
  [extrusion,extrusionSource,"82c8acdf00d87e61c8c22ffe45295ad8808f79da3436e6d428d132158d5f214e"],
] as const;
export const updates=new Map<string,string>();
export const plan=owner.map(([path,transform,expected])=>{
  const source=readFileSync(path,"utf8");
  const before=hash(source);
  assert.equal(before,pins.get(path));
  const body=transform(source);
  assert.equal(hash(body),expected);
  updates.set(path,body);
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after:expected,bytes:Buffer.byteLength(body)};
});
