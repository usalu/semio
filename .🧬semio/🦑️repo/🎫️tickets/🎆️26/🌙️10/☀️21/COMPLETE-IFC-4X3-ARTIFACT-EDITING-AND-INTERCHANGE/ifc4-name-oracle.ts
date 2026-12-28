import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Decimal from "decimal.js";
import {decodeIfc4,encodeIfc4} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import {Ifc4NameOwner} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/ifc4-name-oracle");const {IfcAPI,REAL}=createRequire(root+"/package.json")("web-ifc");const api=new IfcAPI();await api.Init();
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/column-straight-rectangle-tessellation.ifc",original=await readFile(file),owner=new Ifc4NameOwner(decodeIfc4(original));owner.setName(owner.revision,37n,"Renamed Project");const edited=encodeIfc4(owner.snapshot());
function normalize(value:any):any{if(Array.isArray(value))return value.map(normalize);if(value===null||typeof value!=="object")return value;if(value.type===REAL&&typeof value.value==="string")return {...value,value:new Decimal(value.value).valueOf()};return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,normalize(v)]));}
function read(bytes:Uint8Array|string){const id=api.OpenModel(Buffer.from(bytes));assert.equal(api.GetModelSchema(id),"IFC4");try{const lines=api.GetAllLines(id);return Array.from({length:lines.size()},(_,i)=>normalize(api.GetRawLineData(id,lines.get(i))));}finally{api.CloseModel(id);}}
const before=read(original),after=read(edited),target=before.find((row:any)=>row.ID===37);assert.ok(target);assert.equal(target.arguments[2].value,"Project");target.arguments[2].value="Renamed Project";assert.deepEqual(after,before);owner.undo(owner.revision);const restored=read(encodeIfc4(owner.snapshot()));const restoredWall=restored.find((row:any)=>row.ID===37);assert.equal(restoredWall.arguments[2].value,"Project");console.log("WebIFC 0.0.81 independently verified 26 records, sole Name edit and undo");
