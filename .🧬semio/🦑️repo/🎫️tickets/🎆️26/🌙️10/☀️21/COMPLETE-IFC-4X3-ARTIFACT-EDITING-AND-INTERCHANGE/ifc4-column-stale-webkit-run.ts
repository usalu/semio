/** 🍎 Verifies live retained property draft invalidation in the actual native WebKit editor. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";

const runner=resolve(import.meta.dirname,"ifc4-inch-column-webkit-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
const records=[
  "#1310=IFCPROPERTYSINGLEVALUE('Label',$,IFCLABEL('Existing'),$);",
  "#1311=IFCPROPERTYSET('0VR9VgJ8P5X9qES$MRi_N4',$,'Independent',$,(#1310));",
  "#1312=IFCRELDEFINESBYPROPERTIES('0VR9VgJ8P5X9qES$MRi_N5',$,$,$,(#512),#1311);",
];
const boundary="\nENDSEC;\nEND-ISO-10303-21;";
const original='const {before,after}=inchColumnFixture();';
const replacement="const fixture=inchColumnFixture(),before=fixture.before.replace("+
  JSON.stringify(boundary)+","+JSON.stringify("\n"+records.join("\n")+boundary)+"),after=fixture.after.replace("+
  JSON.stringify(boundary)+","+JSON.stringify("\n"+records.join("\n")+boundary)+");";
once(original,replacement.replaceAll("\\","\\\\").replaceAll("'","\\'"));
once("wk-inch-column-source.ifc","wk-column-stale-source.ifc");
once("inch-column-wk-","column-stale-wk-");
const editPhase="probe=replace(probe,\"    mark(\\\"edit\\\");\",\"    (await control(\\\"inspect-properties\\\")).click();\\n    const props=await control(\\\"property-selector\\\");\\n    await wait(()=>[...props.options].some(option=>option.value===\\\"o:1312:1311:1310\\\"));\\n    select(props,\\\"o:1312:1311:1310\\\");\\n    (await control(\\\"earlier-property-check\\\")).click();\\n    const field=await control(\\\"property-value\\\");\\n    await wait(()=>!field.readOnly);\\n    select(field,\\\"Unsubmitted label\\\",\\\"input\\\");\\n    mark(\\\"edit\\\");\");\n";
const verify="probe=replace(probe,\"    if(canvas.toDataURL()===frame)\",\"    if(field.value!==\\\"Unsubmitted label\\\"||!field.readOnly||!props.disabled||\\n       byId(\\\"property-status\\\").textContent!==\\\"Das Modell wurde geändert. Ihr Entwurf bleibt erhalten. Untersuchen Sie die Eigenschaften erneut.\\\")\\n      throw Error(\\\"The unrelated edit did not leave the draft visible and stale\\\");\\n    (await control(\\\"inspect-properties\\\")).click();\\n    await wait(()=>byId(\\\"diagnostic-navigation-confirm\\\")?.open);\\n    (await control(\\\"diagnostic-navigation-discard\\\")).click();\\n    await wait(()=>!props.disabled);\\n    if(canvas.toDataURL()===frame)\");\n";
once("+source.slice(quantityEnd);","+"+JSON.stringify(editPhase+verify)+"+source.slice(quantityEnd);");
plugin({name:"column-stale-draft-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-inch-column-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);
