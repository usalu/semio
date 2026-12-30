/** 🎚️ Composes bounded intermediate geometry frames with native swept disk radius editing. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,existsSync} from "node:fs";
import {relative,resolve} from "node:path";
import {intermediateV2Release} from "./ifc-intermediate-frame-v2-release.ts";
import {app,html,build,updates as disk} from "./ifc-disk-radius-portable.ts";
import {diskRadiusApp} from "./ifc-disk-radius-ui-overlay.ts";

export {app,html,build};
export const scope="ifc-standalone-intermediate-and-disk-radius";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const release=intermediateV2Release();
assert.equal(release.removals.size,0);
const frames=new Map([...release.updates].map(([file,contents])=>[resolve(file),contents]));
assert.deepEqual([...frames.keys()].filter(file=>disk.has(file)),[app]);
const composedApp=diskRadiusApp(frames.get(app)!);
export const updates=new Map([...frames,...disk,[app,composedApp]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:existsSync(file)?hash(readFileSync(file)):null,after:hash(result),bytes:Buffer.byteLength(result)}));
