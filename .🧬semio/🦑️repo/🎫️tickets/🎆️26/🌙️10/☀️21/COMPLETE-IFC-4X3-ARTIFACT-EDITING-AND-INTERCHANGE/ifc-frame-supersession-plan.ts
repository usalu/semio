import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,frameSupersessionSource} from "./ifc-frame-supersession-overlay.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),before=readFileSync(app,"utf8");assert.equal(hash(before),"39438936ef17b021765adb5477e0e83ed2fe16f375e0ca1ade6b5fe6fc583aff");
const after=frameSupersessionSource(before),plan={version:1,file:relative(process.cwd(),app),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after),overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-frame-supersession-overlay.ts"),"utf8"))};writeFileSync(resolve(import.meta.dirname,"ifc-frame-supersession-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
