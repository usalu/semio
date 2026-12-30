import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {sourceFile as typePreview,preimage,csgTypeSource} from "./ifc-csg-type-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve(dirname(typePreview),"../🧪️prototype");
const source=readFileSync(typePreview,"utf8");
assert.equal(sha(source),preimage);
const after=csgTypeSource(source);
assert.equal(sha(after),"7764c3d69daa3ec83fbe3758e1ac1cef4fa911bc00a5dc6e646f38b2223d099e");
export const updates=new Map([[typePreview,after]]);
export const plan=[{file:relative(process.cwd(),typePreview).split(sep).join("/"),before:preimage,after:sha(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-csg-types",files:plan},null,2));
