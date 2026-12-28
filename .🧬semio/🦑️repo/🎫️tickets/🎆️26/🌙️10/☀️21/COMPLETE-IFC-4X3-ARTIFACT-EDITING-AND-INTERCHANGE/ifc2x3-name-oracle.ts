import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {decodeIfc2x3,encodeIfc2x3} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import {Ifc2x3NameOwner} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/ifc2x3-name-oracle");const {IfcAPI}=createRequire(root+"/package.json")("web-ifc");const api=new IfcAPI();await api.Init();
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/placed-extrusion.ifc",original=await readFile(file),owner=new Ifc2x3NameOwner(decodeIfc2x3(original));owner.setName(owner.revision,17n,"Worker Wall");const edited=encodeIfc2x3(owner.snapshot());
function read(bytes:Uint8Array|string){const id=api.OpenModel(Buffer.from(bytes));assert.equal(api.GetModelSchema(id),"IFC2X3");try{const lines=api.GetAllLines(id);return Array.from({length:lines.size()},(_,i)=>api.GetRawLineData(id,lines.get(i)));}finally{api.CloseModel(id);}}
const before=read(original),after=read(edited),target=before.find((row:any)=>row.ID===17);assert.ok(target);assert.equal(target.arguments[2].value,"Placed Wall");target.arguments[2].value="Worker Wall";assert.deepEqual(after,before);owner.undo(owner.revision);const restored=read(encodeIfc2x3(owner.snapshot()));const restoredWall=restored.find((row:any)=>row.ID===17);assert.equal(restoredWall.arguments[2].value,"Placed Wall");console.log("WebIFC 0.0.81 independently verified 17 records, sole Name edit and undo");
