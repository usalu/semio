/** 🏗️ Stages private round IFC column creation in the existing storey workflow. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,author,authorSource,index,indexSource,pins,schema,schemaSource} from "./ifc-round-create-overlay.ts";

const root=dirname(app);
export {app};
export const html=index,build=join(root,"build.ts");
export const scope="ifc-standalone-round-column-creation";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=[
  [app,appSource,"348a62f8d2c4fcb770590dcb3ff7abec6b9c7f2496f0b20ebd864437ca1149bc"],
  [author,authorSource,"7e6cabf96faea155d2ceec38f9bef7f827ed155506f559cec07e77752a58d25c"],
  [index,indexSource,"bd27d400de835c64de5c810ea63d53922f799bf039e5b7cd066f35c02652281c"],
  [schema,schemaSource,"63d67de19e41291510d6eae09d788f4663ed994d8008c97824c09ca48064bf0c"],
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
