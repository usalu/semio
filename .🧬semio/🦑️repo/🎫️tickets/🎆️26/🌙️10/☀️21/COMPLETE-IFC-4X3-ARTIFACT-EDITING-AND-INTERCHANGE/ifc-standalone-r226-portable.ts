/** 🛣️ Stages validated IFC shell-based surface model previews. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join,relative,resolve} from "node:path";
import {geometryFile,surfaceFile,preimages,updates as shellUpdates} from "./ifc-shell-surface-overlay.ts";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-shell-based-surfaces";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=shellUpdates();
const postimages=new Map([
  [geometryFile,"1f1cd852f880c324a61d17fd47d1968e098bb4dd29f1c7115a62c5c3fc79d8b6"],
  [surfaceFile,"8896f327e320d05c212a06fb77a2fee6430d156bfae23fe7389a679fba94e8d2"],
]);
export const plan=[...updates].map(([path,body])=>{
  const after=hash(body);
  assert.equal(after,postimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before:preimages.get(path),after,bytes:Buffer.byteLength(body)};
});
