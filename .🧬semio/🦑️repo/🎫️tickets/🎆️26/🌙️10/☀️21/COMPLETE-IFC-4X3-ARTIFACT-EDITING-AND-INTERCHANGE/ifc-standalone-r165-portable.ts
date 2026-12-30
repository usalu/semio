import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative,resolve,sep} from "node:path";
import {updates as selection} from "./ifc-ordinary-selection-r164-overlay.ts";
import {updates as geometry} from "./ifc-full-revolve-overlay.ts";

export const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app=resolve(prototype,"app.ts"), revolve=resolve(prototype,"../🚪️io/geometry/revolve.ts");
const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
assert.deepEqual([...selection.keys()],[app]);
assert.deepEqual([...geometry.keys()],[revolve]);
export const updates=new Map([...selection,...geometry]);
export const plan=[...updates].map(([file,next])=>({
  file:relative(process.cwd(),file).split(sep).join("/"),
  before:sha(readFileSync(file,"utf8")),
  after:sha(next),
  bytes:Buffer.byteLength(next),
}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-selection-and-revolve",files:plan},null,2));
