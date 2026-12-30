/** 🔗 Independently parse the connected beam refusal fixture. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {join} from "node:path";
const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
const fixture=process.env.IFC_BEAM_CONNECTED_MATERIAL_FIXTURE??(process.env.IFC_CAPTURE_DIR ? join(process.env.IFC_CAPTURE_DIR,"ifc-beam-connected-material-before.ifc") : new URL("./🗑️generated/ifc-beam-connected-material-before.ifc",import.meta.url));
const input=await readFile(fixture);
await api.Init();const model=api.OpenModel(input);try{
 const relation=api.GetLine(model,70),beam=api.GetLine(model,41),slab=api.GetLine(model,21);
 assert.equal(relation.type,web.IFCRELCONNECTSELEMENTS);assert.equal(relation.GlobalId.value,"0SSSSSSSSSSSSSSSSSSSSS");assert.equal(relation.ConnectionGeometry,null);assert.equal(relation.RelatingElement.value,41);assert.equal(relation.RelatedElement.value,21);assert.equal(beam.type,web.IFCBEAM);assert.equal(slab.type,web.IFCSLAB);
 const ids=api.GetLineIDsWithType(model,web.IFCRELCONNECTSELEMENTS);assert.equal(ids.size(),1);assert.equal(ids.get(0),70);
 console.log(JSON.stringify({schema:api.GetModelSchema(model),relation:relation.expressID,relating:beam.expressID,related:slab.expressID,scope:"WebIFC parse and typed reference checks; not full EXPRESS validation"}));
}finally{api.CloseModel(model);api.Dispose();}
