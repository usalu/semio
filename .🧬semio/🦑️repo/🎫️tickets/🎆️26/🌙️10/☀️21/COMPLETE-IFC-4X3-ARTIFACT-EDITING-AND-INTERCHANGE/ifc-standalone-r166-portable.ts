import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {app,diagnosticReplaySource,preimage} from "./ifc-diagnostic-replay-overlay.ts";
import {updates as selections} from "./ifc-property-r165-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(sha(before),preimage);
assert.deepEqual([...selections.keys()],[app]);
const selected=selections.get(app)!;
assert.equal(sha(selected),"fa169698b7689f5d3b7096bfc56a102ed07f357595ad0fe45dd99680342c172d");
const after=diagnosticReplaySource(selected);
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-drafts-and-diagnostic-replay",files:plan},null,2));
