import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {file,preimage,roundedTSource} from "./ifc-rounded-t-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const original=readFileSync(file,"utf8");
assert.equal(digest(original),preimage);
const updated=roundedTSource(original);
const after="f9845ed6f7dfa136563ab4ef958d33691e2db55f79cd940854cb30c3d87c1144";
assert.equal(digest(updated),after);
export const updates=new Map([[file,updated]]);
export const plan=[{file:relative(process.cwd(),file).split(sep).join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-rounded-t-profile",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
