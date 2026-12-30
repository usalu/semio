import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {sourceFile as app,preimage,panTapSource} from "./ifc-pan-tap-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
const after=panTapSource(before);
assert.equal(sha(after),"c2a1c8eb355f4887b1c71b9dad779c584fc488508dddb680cb416ea6e375aa63");
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main) {
  const body=JSON.stringify({version:1,scope:"ifc-standalone-pan-selection",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,body);
  console.log(sha(body));
}
