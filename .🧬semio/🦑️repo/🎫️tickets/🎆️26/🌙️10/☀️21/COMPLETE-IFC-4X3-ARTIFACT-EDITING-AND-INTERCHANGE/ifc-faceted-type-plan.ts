import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {sourceFile,preimage,facetedTypeSource} from "./ifc-faceted-type-overlay.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),before=readFileSync(sourceFile,"utf8");assert.equal(hash(before),preimage);
const after=facetedTypeSource(before),plan={version:1,file:relative(process.cwd(),sourceFile),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after),overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-faceted-type-overlay.ts"),"utf8"))};writeFileSync(resolve(import.meta.dirname,"ifc-faceted-type-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
