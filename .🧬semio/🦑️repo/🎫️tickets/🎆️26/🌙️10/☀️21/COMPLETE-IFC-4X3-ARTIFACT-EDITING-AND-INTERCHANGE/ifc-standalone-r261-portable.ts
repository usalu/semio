import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {labelGridApp,labelGridAxis,labelGridRender} from "./ifc-grid-labels-overlay.ts";
import {source as openingNoop} from "./ifc-opening-noop-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-authored-grid-labels";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(app)),"289e6cbd3e5c2d11e07008598ed1e2dd0cb3447c8a7d550501e841de80192278");
for(const [file,pin] of [
 ["ifc-grid-labels-overlay.ts","fb509497394df4c39dbd025f411efa7a81889e1527bd9e795e7544e071ffdab9"],
 ["ifc-opening-noop-overlay.ts","1e888f072dee61b6e764696824b1eacc6d1dd1ff860782c7bef9f6029f576bd4"]
] as const)assert.equal(hash(readFileSync(join(import.meta.dirname,file))),pin);
const original=readFileSync(app,"utf8"),labelled=labelGridApp(original),opening=openingNoop(original);
assert.equal(hash(labelled),"3da559e8e00448dfe8e48004ad7c9d33538119466e78de280067d8d327c3a7ac");
assert.equal(hash(opening),"12e21270a2be9975793fa9099ac45bb2735fab4aa370762b269c9f0218dc6e47");
const combined=labelGridApp(opening);
assert.equal(combined,openingNoop(labelled));
export const updates=new Map<string,string>();
export const plan=[{path:app,transform:()=>combined},{path:join(root,"axis-preview.ts"),transform:labelGridAxis},{path:join(root,"render.ts"),transform:labelGridRender}].map(({path,transform})=>{
 const before=readFileSync(path,"utf8"),updated=transform(before);
 updates.set(path,updated);
 return {file:relative(process.cwd(),path).replaceAll("\\","/"),before:hash(before),after:hash(updated),bytes:Buffer.byteLength(updated)};
});
