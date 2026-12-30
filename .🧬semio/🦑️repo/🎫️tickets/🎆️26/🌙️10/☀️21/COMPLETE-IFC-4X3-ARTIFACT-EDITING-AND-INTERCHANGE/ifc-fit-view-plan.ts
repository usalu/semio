import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,writeFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {app,viewport,fitAppSource,fitViewportSource} from "./ifc-fit-view-overlay.ts";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex"),a=readFileSync(app,"utf8"),v=readFileSync(viewport,"utf8");assert.equal(hash(a),"4e0d1ec8327f211f88241978733c0a5e2f4702c6d4b1f1cef37a6034691126a5");assert.equal(hash(v),"ad9587722c77290f5aec113155c4f78c656d9062a92a5bfac1d511ff9737fb2b");
const changes=[[app,a,fitAppSource(a)],[viewport,v,fitViewportSource(v)]].map(([file,before,after])=>({file:relative(process.cwd(),file),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)})),plan={version:1,changes,overlay:hash(readFileSync(resolve(import.meta.dirname,"ifc-fit-view-overlay.ts"),"utf8"))};writeFileSync(resolve(import.meta.dirname,"ifc-fit-view-plan.json"),JSON.stringify(plan,null,2)+"\n");console.log(JSON.stringify(plan));
