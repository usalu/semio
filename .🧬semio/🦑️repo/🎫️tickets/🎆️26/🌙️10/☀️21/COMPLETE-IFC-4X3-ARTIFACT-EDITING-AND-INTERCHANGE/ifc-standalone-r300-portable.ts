/** 🎯 Keeps passive interim frame presentation outside the selection generation. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=join(root,"🧪️prototype");
export const app=join(directory,"app.ts"),html=join(directory,"index.html"),build=join(directory,"build.ts");
export const scope="ifc-standalone-intermediate-selection-custody";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(app,"utf8");
const anchor="interimShown=true;rendered=undefined;pickGeneration++;downloadPreview.disabled=true;";
assert.equal(source.split(anchor).length,2);
const updated=source.replace(anchor,"interimShown=true;rendered=undefined;downloadPreview.disabled=true;");
export const updates=new Map([[app,updated]]);
export const plan=[{file:relative(process.cwd(),app).replaceAll(String.fromCharCode(92),"/"),before:hash(source),after:hash(updated),bytes:Buffer.byteLength(updated)}];
