/** 🎚️ Places desktop inspector sizing after the primary IFC edit controls. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-inspector-control-order";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const source=readFileSync(html,"utf8");
assert.equal(hash(source),"de4d6fc47ac74d2edba6beb8f7fe41b50dc651f1f8d637e9687a5297d8f1aeee");
const control=/^ {12}<label id="inspector-size">[^\n]+<\/label>\n/gmu;
const matches=[...source.matchAll(control)];
assert.equal(matches.length,1);
const spatial='            <div id="spatial-browser" hidden>';
assert.equal(source.split(spatial).length,2);
const updated=source.replace(control,"").replace(spatial,()=>matches[0]![0]+spatial);
export const updates=new Map([[html,updated]]);
export const plan=[{file:relative(process.cwd(),html).split("\\").join("/"),before:hash(source),after:hash(updated),bytes:Buffer.byteLength(updated)}];
