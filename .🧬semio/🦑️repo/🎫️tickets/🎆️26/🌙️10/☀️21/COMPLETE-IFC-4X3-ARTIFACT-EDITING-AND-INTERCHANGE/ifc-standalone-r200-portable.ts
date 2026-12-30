import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,relative,sep} from "node:path";
import {sourceFile,preimage,uProfileSource} from "./ifc-u-profile-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const original=readFileSync(sourceFile,"utf8");
assert.equal(digest(original),preimage);
const updated=uProfileSource(original);
const after="b1c617b25ee63ba3184a238b3d907f4f2e436d2c56fda48ddb19b0edc5163384";
assert.equal(digest(updated),after);
export const updates=new Map([[sourceFile,updated]]);
export const plan=[{file:relative(process.cwd(),sourceFile).split(sep).join("/"),before:preimage,after,bytes:Buffer.byteLength(updated)}];
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-u-profile",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
