import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sourceFile as app,preimage,duplicateDraftSource} from "./ifc-duplicate-draft-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
const after=duplicateDraftSource(before);
assert.equal(sha(after),"2dfdf9cba707ee1f20db9baea6c33f44bd282e528ff261236b837ff358dca557");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-duplicate-drafts",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
