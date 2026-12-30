/** 🔑 Exact raw STEP geometry ownership candidate. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,geometry,ownershipUpdates} from "./ifc-step-geometry-ownership-overlay.ts";

const root=dirname(app);
export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-step-preview-ownership";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-step-geometry-ownership-overlay.ts"))),"2cd75ccb7e65a93d3a6d9dca9d4d48559d1ae5f269dd0fa9360d30b5e64dcf1d");
export const updates=ownershipUpdates();
export const plan=[
  {path:geometry,before:"db51014c2fa0c8b3851a27dc0492601c1e23c8a8e4bbeb1d980c64036e46c201",after:"e13ed044fee05711e37b76e7725403fd5d05c04904ba8d350181254682e8c4d6"},
  {path:app,before:"697e645b7ebf4eccd25a2984e361c1ed224a5e2c379a95c6942db7e58dd627e6",after:"db5a64ff015681f068fb3d96487afcb8f6bba9246712ade8354bfae490a3c95a"},
].map(({path,before,after})=>{
  const result=updates.get(path)!;
  assert.equal(hash(readFileSync(path)),before);
  assert.equal(hash(result),after);
  return {file:relative(process.cwd(),path).replaceAll("\\","/"),before,after,bytes:Buffer.byteLength(result)};
});
