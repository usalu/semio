/** 🍎 Verifies exact native inch history for a larger full IFC4 model in system WebKit. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import spec from "./ifc4-large-column-cases.json";

const runner=resolve(import.meta.dirname,"ifc4-inch-column-webkit-run.ts");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
const records=Array.from({length:spec.extraRecords},(_,index)=>
  "#"+(spec.firstId+index)+"=IFCCARTESIANPOINT((0.,0.,0.));").join("\n")+"\n";
const boundary="ENDSEC;\nEND-ISO-10303-21;";
const original='const {before,after}=inchColumnFixture();';
const replacement="const fixture=inchColumnFixture(),before=fixture.before.replace("+
  JSON.stringify(boundary)+","+JSON.stringify(records+boundary)+"),after=fixture.after.replace("+
  JSON.stringify(boundary)+","+JSON.stringify(records+boundary)+");";
once(original,replacement.replaceAll("\\","\\\\").replaceAll("'","\\'"));
once("wk-inch-column-source.ifc","wk-large-inch-column-source.ifc");
once("inch-column-wk-","large-inch-column-wk-");
plugin({name:"large-column-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-inch-column-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);
