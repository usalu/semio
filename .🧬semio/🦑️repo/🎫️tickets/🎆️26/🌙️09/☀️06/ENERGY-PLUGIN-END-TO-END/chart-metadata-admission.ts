import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020";
const {chartReadoutV1,chartNearestV1,chartSentenceV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📈️chart-readout/🧮️nearest/🟦️.ts"));
const load=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const validate=new Ajv2020({strictTuples:false}).compile(load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart/🎯️readout/🧬️schema/🔣️.json"));
const rows=load("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/📈️chart-readout/metadata-admission.json");
for(const row of rows){
 const valid=row.records.filter(validate);
 const header=valid.find((record:any)=>record.chartReadout)?.chartReadout;
 const series=header?valid.filter((record:any)=>record.chartSeries).map((record:any)=>record.chartSeries.name):[];
 assert.equal(series.length ? header.label : null,row.label);
 assert.deepEqual(series,row.series);
 const result=chartReadoutV1(row.records);
 assert.equal(result?.label??null,row.label,row.name);
 assert.deepEqual(result?.series.map((item:any)=>item.name)??[],row.series,row.name);
 if(result)assert.equal(chartSentenceV1(result,chartNearestV1(result,10,100)!),"January: 42 kWh");
}
console.log(rows.length+" metadata samples pass chart and independent Ajv 2020");
