import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {app,viewport,fitAppSource,fitViewportSource} from "./ifc-fit-view-overlay.ts";
import {extrudedTypeUpdates} from "./ifc-extruded-type-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8"),viewportBefore=readFileSync(viewport,"utf8");
assert.equal(sha(before),"4e0d1ec8327f211f88241978733c0a5e2f4702c6d4b1f1cef37a6034691126a5");
assert.equal(sha(viewportBefore),"ad9587722c77290f5aec113155c4f78c656d9062a92a5bfac1d511ff9737fb2b");
export const updates=new Map([[app,fitAppSource(before)],[viewport,fitViewportSource(viewportBefore)],...extrudedTypeUpdates()]);
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:sha(readFileSync(file,"utf8")),after:sha(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-fit-and-extruded-types",files:plan},null,2));
