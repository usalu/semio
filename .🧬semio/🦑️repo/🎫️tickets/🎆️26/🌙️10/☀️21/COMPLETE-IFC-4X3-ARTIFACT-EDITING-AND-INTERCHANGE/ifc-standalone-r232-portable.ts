/** 📐 Stages declared SI quantity units and bounded schema reference parsing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {files,preimages,updates as unitUpdates} from "./ifc-earlier-unit-overlay.ts";
import {sourceFile,preimage,shapeReference} from "./ifc-shape-reference-overlay.ts";
const root=dirname(files.panel);
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-si-quantities-and-schema-paths";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const input=readFileSync(sourceFile,"utf8");
export const updates=unitUpdates();
updates.set(sourceFile,shapeReference(input));
const expectedPreimages=new Map([...preimages,[sourceFile,preimage]]);
const postimages=new Map([
  [files.query,"844cdb3ec84a3125de387aca024a386804e57ff6dab34723d4ed943916c67aa8"],
  [files.panel,"b4c756342e34b75772d5319dafb06e07837006d2ebf0d07c1de7ff11a68559d4"],
  [sourceFile,"749f232865983b0ae2dfc9f66feb7adc508493fd3aea6a09386af610268d0de4"],
]);
export const plan=[...updates].map(([path,updated])=>{
  const before=hash(readFileSync(path)),after=hash(updated);
  assert.equal(before,expectedPreimages.get(path));
  assert.equal(after,postimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
