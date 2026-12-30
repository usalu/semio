import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";

const require=createRequire(import.meta.url),web=require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();
const source=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/slab-openings.ifc");
await api.Init();
const model=api.OpenModel(new Uint8Array(await readFile(source)));
try {
 const get=id=>api.GetLine(model,id);
 assert.equal(get(328).RelatingBuildingElement.value,303);
 assert.equal(get(328).RelatedOpeningElement.value,325);
 assert.equal(get(339).RelatingBuildingElement.value,303);
 assert.equal(get(339).RelatedOpeningElement.value,336);
 assert.equal(get(325).PredefinedType,null);
 assert.equal(get(336).PredefinedType.value,"RECESS");
 assert.equal(get(102).Prefix.value,"MILLI");
 assert.equal(get(102).Name.value,"METRE");
 assert.equal(get(318).Radius.value*0.001,0.05);
 assert.equal(get(329).XDim.value*0.001,1);
 assert.equal(get(329).YDim.value*0.001,0.5);
 assert.equal(get(322).Depth.value*0.001,0.2);
 assert.equal(get(333).Depth.value*0.001,0.05);
 assert.equal(get(322).SweptArea.value,318);
 assert.equal(get(333).SweptArea.value,329);
 assert.equal(get(327).PlacementRelTo,null);
 assert.equal(get(338).PlacementRelTo,null);
 console.log("WebIFC 0.0.81: official slab opening source relations, profiles, unit, dimensions and placements verified");
} finally {api.CloseModel(model);}
