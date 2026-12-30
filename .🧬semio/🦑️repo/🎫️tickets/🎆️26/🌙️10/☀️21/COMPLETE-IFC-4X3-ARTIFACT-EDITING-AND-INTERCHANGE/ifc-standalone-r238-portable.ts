/** 🔬 Builds the directrix keyboard correction without changing ordinary files. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {restoreDirectrixKeyboardFocus} from "./ifc-directrix-keyboard-focus-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-directrix-keyboard-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8"),before=hash(source);
assert.equal(before,"2ddb79b890d2b88ac30da41726ae8bcad98b3fef8d5a1a5d97e756f12a4db374");
const next=restoreDirectrixKeyboardFocus(source);
export const updates=new Map([[app,next]]);
export const plan=[{file:relative(process.cwd(),app).split("\\").join("/"),before,after:hash(next),bytes:Buffer.byteLength(next)}];
