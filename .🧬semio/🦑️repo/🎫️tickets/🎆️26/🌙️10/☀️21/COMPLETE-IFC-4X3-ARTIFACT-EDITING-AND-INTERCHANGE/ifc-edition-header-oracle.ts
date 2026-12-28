import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import Decimal from "decimal.js";
import {decodeIfc2x3,encodeIfc2x3} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🟦️.ts";
import {Ifc2x3NameOwner} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
import {decodeIfc4,encodeIfc4} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
import {Ifc4NameOwner} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts";
const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/ifc-real-oracle"),{IfcAPI,FILE_NAME,REAL}=createRequire(root+"/package.json")("web-ifc"),api=new IfcAPI();await api.Init();
function norm(value:any):any{if(Array.isArray(value))return value.map(norm);if(value===null||typeof value!=="object")return value;if(value.type===REAL&&typeof value.value==="string")return {...value,value:new Decimal(value.value).valueOf()};return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,norm(v)]));}
function read(bytes:Uint8Array|string){const id=api.OpenModel(Buffer.from(bytes));try{const lines=api.GetAllLines(id);return{schema:api.GetModelSchema(id),header:norm(api.GetHeaderLine(id,FILE_NAME)),records:Array.from({length:lines.size()},(_,i)=>norm(api.GetRawLineData(id,lines.get(i))))};}finally{api.CloseModel(id);}}
const rootDir="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/",cases=[{edition:"IFC2X3",file:rootDir+"🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/placed-extrusion.ifc"},{edition:"IFC4",file:rootDir+"4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️official/column-straight-rectangle-tessellation.ifc"}];
for(const c of cases){const source=await readFile(c.file);const owner=c.edition==="IFC4"?new Ifc4NameOwner(decodeIfc4(source)):new Ifc2x3NameOwner(decodeIfc2x3(source));const before=read(source);owner.setFileName(owner.revision,"worker.ifc");const encode=()=>owner instanceof Ifc4NameOwner?encodeIfc4(owner.snapshot()):encodeIfc2x3(owner.snapshot());const edited=read(encode());assert.equal(edited.schema,c.edition);assert.deepEqual(edited.records,before.records);const expected=structuredClone(before.header);expected.arguments[0].value="worker.ifc";assert.deepEqual(edited.header,expected);owner.undo(owner.revision);const restored=read(encode());assert.deepEqual(restored,before);console.log(c.edition,"header-only edit and undo verified");}
