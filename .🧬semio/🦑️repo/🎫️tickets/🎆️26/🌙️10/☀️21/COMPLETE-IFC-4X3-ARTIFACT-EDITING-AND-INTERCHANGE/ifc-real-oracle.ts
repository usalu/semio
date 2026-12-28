import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {createRequire} from "node:module";
import {decodeIfc4} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/🟦️.ts";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎛️set-entity-arg-applied/⬅️before.ifc",source=await readFile(file,"utf8");const root=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/ifc-real-oracle"),{IfcAPI}=createRequire(root+"/package.json")("web-ifc"),api=new IfcAPI();await api.Init();
for(const token of ["1E-05","1.E-05","1.0E-05","1.2E3.",".5"]){const text=source.replace("1E-05",token);let first;try{decodeIfc4(text);first="accepted";}catch(error){first=String(error);}let web;try{const id=api.OpenModel(Buffer.from(text));const row=api.GetRawLineData(id,10);web={schema:api.GetModelSchema(id),precision:row?.arguments?.[3]};api.CloseModel(id);}catch(error){web={error:String(error)};}console.log(JSON.stringify({token,first,web}));}
