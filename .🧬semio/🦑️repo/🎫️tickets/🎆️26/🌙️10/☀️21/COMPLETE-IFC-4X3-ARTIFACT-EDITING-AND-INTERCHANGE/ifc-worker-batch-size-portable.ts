/** 🏎️ Tests a larger cooperative batch solely in the isolated native STEP worker. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-worker-batch-experiment";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const file=join(root,"🚪️io/geometry.ts"),before=readFileSync(file,"utf8");
const anchor="    const captured=captureIfcGeometryControl({progress});";
assert.equal(before.split(anchor).length,2);
const after=before.replace(anchor,"    const captured=captureIfcGeometryControl({progress,batchSize:1024});");
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(before),after:hash(after),bytes:Buffer.byteLength(after)}];
