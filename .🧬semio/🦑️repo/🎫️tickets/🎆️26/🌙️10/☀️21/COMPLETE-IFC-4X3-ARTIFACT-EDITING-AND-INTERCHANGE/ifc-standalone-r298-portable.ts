/** 🎞️ Freezes bounded intermediate frames while retaining authoritative final previews. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {intermediateR297Release} from "./ifc-intermediate-frame-r297-release.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-intermediate-preview";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const release=intermediateR297Release();
assert.equal(release.removals.size,0);
export const updates=new Map([...release.updates].map(([file,contents])=>[resolve(file),contents]));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
