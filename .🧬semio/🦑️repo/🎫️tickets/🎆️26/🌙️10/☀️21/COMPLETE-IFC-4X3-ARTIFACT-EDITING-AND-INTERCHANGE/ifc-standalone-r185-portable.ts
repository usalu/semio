import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sourceFile as app,dropGateSource} from "./ifc-drop-gate-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const preimage = "cfb530b8e4dfd2dc937cc1f58c4fc1ba71d1297b75595538bca1e8d13bf2f1d9";
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
const after=dropGateSource(before);
assert.equal(sha(after),"2819c4852677d755509392e9caed33037e7356308280c5f97ba734d5984f97cf");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-modal-drop",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
