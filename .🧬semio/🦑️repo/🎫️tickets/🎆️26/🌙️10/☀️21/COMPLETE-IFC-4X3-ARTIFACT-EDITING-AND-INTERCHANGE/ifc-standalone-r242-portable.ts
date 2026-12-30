/** 🔎 Builds the earlier eligibility focus correction against exact R241 source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {file as geometry, preimage as geometryBefore, update as updateGeometry} from "./ifc-road-seam-overlay.ts";
import {retainEarlierEligibilityFocus} from "./ifc-earlier-eligibility-focus-overlay.ts";

const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-road-seam-and-edit-focus";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const panel=join(root,"earlier-property-panel.ts"),source=readFileSync(panel,"utf8"),before=hash(source);
assert.equal(before,"f135a5fc792e8e4b992a0601a3f25e095f4be05d521bc27ba46f2c6986152e00");
const next=retainEarlierEligibilityFocus(source);
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-road-seam-overlay.ts"))),"d5790798cc0966fa28e769782ae52fbb31cfca8ec43926476013e902358d9e9f");
const seam=updateGeometry();
assert.equal(hash(seam),"9dba2fe75bffaa8050225f90778c5922666008f78b5b1b619362e3001166b959");
export const updates=new Map([[panel,next],[geometry,seam]]);
export const plan=[{file:relative(process.cwd(),panel).split("\\").join("/"),before,after:hash(next),bytes:Buffer.byteLength(next)},
  {file:relative(process.cwd(),geometry).split("\\").join("/"),before:geometryBefore,after:hash(seam),bytes:Buffer.byteLength(seam)}];
