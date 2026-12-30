import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {app,preimage,typeCameraSource} from "./ifc-type-camera-overlay.ts";
import {app as frameApp,frameSupersessionSource} from "./ifc-frame-supersession-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8");
assert.equal(app,frameApp);
assert.equal(sha(before),preimage);
const after=typeCameraSource(frameSupersessionSource(before));
export const updates=new Map([[app,after]]);
export const plan=[{file:relative(process.cwd(),app).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-fitted-latest-frames",files:plan},null,2));
