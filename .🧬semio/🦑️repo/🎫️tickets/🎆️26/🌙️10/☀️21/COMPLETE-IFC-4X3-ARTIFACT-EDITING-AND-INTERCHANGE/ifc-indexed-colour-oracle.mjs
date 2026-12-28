import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE";
const expected=JSON.parse(await readFile(resolve(root,"🚪️io/🧪️tests/indexed-colour-cases.json"),"utf8"));
const {IfcAPI}=createRequire(import.meta.url)(resolve(ticket,"🗑️generated/web-ifc-proof/web-ifc-api-node.js"));const api=new IfcAPI();await api.Init();const model=api.OpenModel(await readFile(resolve(root,"🧪️fixtures/official",expected.file)));
try {const item=api.GetRawLineData(model,expected.item),map=api.GetRawLineData(model,expected.map),palette=api.GetRawLineData(model,map.arguments[2].value);assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");assert.equal(map.arguments[0].value,expected.item);assert.equal(map.arguments[1],null);assert.deepEqual(palette.arguments[0].map(row=>row.map(v=>Number(v.value))),expected.palette);assert.deepEqual(map.arguments[3].map(v=>v.value),expected.indices);assert.equal(item.arguments[3].length,expected.indices.length);assert.equal(expected.opacity,1);console.log(JSON.stringify({map:expected.map,item:expected.item,triangles:item.arguments[3].length,colors:expected.palette.length}));}finally{api.CloseModel(model);}
