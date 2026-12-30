import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import {sourceFile as typePreview,preimage,booleanTypeSource} from "./ifc-boolean-type-overlay.ts";
import {prototype,updates as appUpdates,plan as appPlan} from "./ifc-type-section-overlay.ts";
export {prototype};
const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
const before=readFileSync(typePreview,"utf8");
assert.equal(sha(before),preimage);
const after=booleanTypeSource(before);
assert.equal(sha(after),"509ce158035b27025ff30c9a4aa30a9967592d50563e28f565fc819ddcae5e4c");
export const updates=new Map([[typePreview,after],...appUpdates]);
export const plan=[{file:relative(process.cwd(),typePreview).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)},...appPlan];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-boolean-types-and-sections",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
