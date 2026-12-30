import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,panel,unloadAppSource,unloadPanelSource} from "./ifc-unload-inspector-overlay.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),a=readFileSync(app,"utf8"),p=readFileSync(panel,"utf8");assert.equal(hash(a),"c9a43dfe7130501ed3e870f6759d87db05f96b7054ed7e21116054d769b4eb7d");assert.equal(hash(p),"db55adf994f57d3b0e786e73bf5e20b2e81242e004c7564d2c39e08b6621986f");
const changes=[[app,a,unloadAppSource(a)],[panel,p,unloadPanelSource(p)]].map(([file,before,after])=>({file:relative(process.cwd(),file),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}));
const plan={version:1,changes,overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-unload-inspector-overlay.ts"),"utf8"))};writeFileSync(resolve(import.meta.dirname,"ifc-unload-inspector-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
