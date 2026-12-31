/** 🍎 Verifies exact native IFC4 column geometry and four quantity roles in system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import cases from "./IFC4-COLUMN-QTO-CASE.json";

const runner=resolve(import.meta.dirname,"ifc4-inch-column-webkit-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
once('import {inchColumnFixture} from "./ifc4-inch-column-fixture.ts";',
  'import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";');
const large=process.env.IFC_COLUMN_QTO_LARGE==="1";
if(large){
  const first=30000,count=5000,rows=Array.from({length:count},(_,index)=>"#"+(first+index)+"=IFCCARTESIANPOINT((0.,0.,0.));").join("\n")+"\n";
  const boundary="ENDSEC;\nEND-ISO-10303-21;";
  const text='const fixture=columnQtoFixture("inches"),before=fixture.before.replace('+JSON.stringify(boundary)+","+JSON.stringify(rows+boundary)+"),after=fixture.after.replace("+JSON.stringify(boundary)+","+JSON.stringify(rows+boundary)+");";
  once("const {before,after}=inchColumnFixture();",text.replaceAll("\\","\\\\").replaceAll("'","\\'"));
}else once("inchColumnFixture();",'columnQtoFixture("inches");');
once("wk-inch-column-source.ifc",large?"wk-large-column-qto-source.ifc":"wk-column-qto-source.ifc");
once("inch-column-wk-",large?"large-column-qto-wk-":"column-qto-wk-");
const values=[cases.inches.lengthAfter,cases.inches.cross,cases.inches.volumeAfter,cases.inches.volumeAfter].map(Number);
const body="    (await control(\"inspect-properties\")).click();\n    const props=await control(\"property-selector\"),expected=__EXPECTED__;\n    const units=[\"in\",\"m²\",\"m³\",\"m³\"];\n    for(let i=0;i<4;i++){\n      const key=\"o:1043:1042:\"+(1038+i);await wait(()=>[...props.options].some(option=>option.value===key));select(props,key);\n      const field=await control(\"property-value\");\n      if(!field.readOnly||Number(field.value.replace(\",\",\".\"))!==expected[i]||!byId(\"property-type\").textContent.endsWith(\": \"+units[i]))\n        throw Error(\"incorrect native column quantity \"+(1038+i));\n    }\n    if(canvas.toDataURL()===frame)".replace("__EXPECTED__",JSON.stringify(values));
const verify="probe=replace(probe,"+JSON.stringify('    if(canvas.toDataURL()===frame)')+","+JSON.stringify(body)+");\n";
once("+source.slice(quantityEnd);","+"+JSON.stringify(verify)+"+source.slice(quantityEnd);");
plugin({name:"column-qto-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-inch-column-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);
