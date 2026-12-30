import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sourceFile as app,preimage,measurePropertySource} from "./ifc-measure-property-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
const after=measurePropertySource(before);
assert.equal(sha(after),"ba17cb0d3dc30f351687b0eb4b830eba1d02f8b2eed00a6c559438256844ce34");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-measure-properties",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
