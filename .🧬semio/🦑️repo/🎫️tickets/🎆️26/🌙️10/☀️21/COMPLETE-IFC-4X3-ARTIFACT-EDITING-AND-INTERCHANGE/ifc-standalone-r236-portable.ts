/** 📐 Stages read-only IFC2x3 measured-property inspection. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {measureInspectionUpdates} from "./ifc2x3-positive-measure-inspector-overlay.ts";
const root=join(process.cwd(),"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-ifc2x3-measured-properties";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc2x3-positive-measure-inspector-overlay.ts"))),"f81c3e1916730007e6dc5e3102ab11cdf4cd3cdd843887978f6f10ecf74bfe78");
const ownerPins=new Map([
  [
    "844cdb3ec84a3125de387aca024a386804e57ff6dab34723d4ed943916c67aa8",
    "93981e7b2d0f112e226cef52e73ef5b258bd8a465b6eb0580fc70ce66545b11c"
  ],
  [
    "f429d8b4068a9ef69f2ea07e830e345359efab7a5ef71ec18a11ce33ce33a92b",
    "4fc8ba839da9e06679a1efaf16549504f3b2efe75cb8ab125f5fdc505f8ad9b3"
  ],
  [
    "da63e806fc12705bb6f078f27a5f78318fc6eb57a429985523869980ef006ee0",
    "7899d4f05910b6d36231990405242ea7a2f1b41783d11be1389262d44174689a"
  ]
]);
export const updates=measureInspectionUpdates();
assert.equal(updates.size,ownerPins.size);
export const plan=[...updates].map(([path,updated])=>{
  const before=hash(readFileSync(path)),after=hash(updated);
  assert.equal(after,ownerPins.get(before));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
