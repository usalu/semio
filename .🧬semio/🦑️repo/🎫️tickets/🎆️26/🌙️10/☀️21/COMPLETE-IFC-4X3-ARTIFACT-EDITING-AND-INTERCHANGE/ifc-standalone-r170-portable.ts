import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {app,panel,unloadAppSource,unloadPanelSource} from "./ifc-unload-inspector-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(app);
const before=readFileSync(app,"utf8"),panelBefore=readFileSync(panel,"utf8");
assert.equal(sha(before),"c9a43dfe7130501ed3e870f6759d87db05f96b7054ed7e21116054d769b4eb7d");
assert.equal(sha(panelBefore),"db55adf994f57d3b0e786e73bf5e20b2e81242e004c7564d2c39e08b6621986f");
export const updates=new Map([[app,unloadAppSource(before)],[panel,unloadPanelSource(panelBefore)]]);
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:sha(readFileSync(file,"utf8")),after:sha(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-inspector-unload",files:plan},null,2));
