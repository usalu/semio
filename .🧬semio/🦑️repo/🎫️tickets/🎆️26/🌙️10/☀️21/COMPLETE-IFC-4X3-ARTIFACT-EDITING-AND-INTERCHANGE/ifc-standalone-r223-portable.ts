/** 🛠️ Stages bounded opening refinement and direct IFC type material ownership. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,pins} from "./ifc-refine-budget-overlay.ts";
import {sourceFile,directType,preimage} from "./ifc-material-direct-type-overlay.ts";

const root=dirname(app);
export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-opening-refinement-and-material-ownership";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const owner=[
  [app,appSource,pins.get(app),"458ad9e9b9bb6d1244bd96a5982bcd8497d1488d24b6a5798f020ce433f998f7"],
  [sourceFile,directType,preimage,"c98d9bdc2116fd22d1423fa8362a144e82c4333cbde672fc544484da433aa7ec"],
] as const;
export const updates=new Map<string,string>();
export const plan=owner.map(([path,transform,expectedBefore,expectedAfter])=>{
  const source=readFileSync(path,"utf8");
  const before=hash(source);
  assert.equal(before,expectedBefore);
  const updated=transform(source);
  assert.equal(hash(updated),expectedAfter);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after:expectedAfter,bytes:Buffer.byteLength(updated)};
});
