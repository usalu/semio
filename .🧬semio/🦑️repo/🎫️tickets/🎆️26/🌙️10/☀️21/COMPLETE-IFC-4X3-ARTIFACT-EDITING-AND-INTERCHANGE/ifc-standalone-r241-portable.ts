/** 🔎 Builds the earlier-property focus correction against exact R240 source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {file as geometry, preimage as geometryBefore, update as updateGeometry} from "./ifc-indexed-straight-disk-overlay.ts";
import {retainEarlierInspectorFocus} from "./ifc-earlier-inspect-focus-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-indexed-straight-and-inspect-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const panel=join(root,"earlier-property-panel.ts"),source=readFileSync(panel,"utf8"),before=hash(source);
assert.equal(before,"f68678eefe979e4e260138eccb62d34f55f7892f43f6b872b672a63da28898fa");
const next=retainEarlierInspectorFocus(source);
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-indexed-straight-disk-overlay.ts"))),"a758709692dc3ccfa8031cee7a29f123f8e2dc9a8d96080948d6dcf1681937c0");
const disk=updateGeometry();
assert.equal(hash(disk),"af2fc37a986a001c7393404c0548cb957f5c950a02e2bc31d977a811feb33bb6");
export const updates=new Map([[panel,next],[geometry,disk]]);
export const plan=[{file:relative(process.cwd(),panel).split("\\").join("/"),before,after:hash(next),bytes:Buffer.byteLength(next)},
  {file:relative(process.cwd(),geometry).split("\\").join("/"),before:geometryBefore,after:hash(disk),bytes:Buffer.byteLength(disk)}];
