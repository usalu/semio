import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sourceFile as app,paceProgressSource} from "./ifc-progress-pacing-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const preimage = "955bd39e238200b8676519505efbef65ca46b70a91617e55349fac24c10a43e7";
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
const after=paceProgressSource(before);
assert.equal(sha(after),"cfb530b8e4dfd2dc937cc1f58c4fc1ba71d1297b75595538bca1e8d13bf2f1d9");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-paced-progress",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
