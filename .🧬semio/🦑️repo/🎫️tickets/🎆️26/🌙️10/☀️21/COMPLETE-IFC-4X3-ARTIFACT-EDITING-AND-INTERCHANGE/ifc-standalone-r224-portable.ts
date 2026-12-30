/** 🎯 Stages IFC refinement with stable isolated framing and keyboard focus. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,appSource,pins} from "./ifc-refine-isolation-overlay.ts";
import {preserveRefineFocus} from "./ifc-refine-keyboard-overlay.ts";

const root=dirname(app);
export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-refinement-view-and-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8");
const before=hash(source);
assert.equal(before,pins.get(app));
const isolated=appSource(source);
assert.equal(hash(isolated),"8ae7c0f21a8bb56611090227a97d66f0a7bb821882394ed899ab94ce215e5b2d");
const updated=preserveRefineFocus(isolated);
const after=hash(updated);
assert.equal(after,"f60dda448d794bd627cad9523d6ed7a6703fd5402a92d42db5a535cf4f64c0a4");
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)}];
