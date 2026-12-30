import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {geometry,revolvedTypeUpdates} from "./ifc-revolved-type-overlay.ts";

const sha=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=resolve(dirname(geometry),"../🧪️prototype");
export const updates=revolvedTypeUpdates();
export const plan=[...updates].map(([file,next])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:sha(readFileSync(file,"utf8")),after:sha(next),bytes:Buffer.byteLength(next)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"ifc-standalone-revolved-types",files:plan},null,2));
