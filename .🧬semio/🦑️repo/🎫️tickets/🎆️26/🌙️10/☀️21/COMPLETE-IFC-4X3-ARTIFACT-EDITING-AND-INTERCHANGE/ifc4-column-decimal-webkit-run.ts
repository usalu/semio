/** 🍎 Verifies exact authored sign and shorthand export with the system WebKit download. */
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
once('const {before,after}=inchColumnFixture();',
  'const base=inchColumnFixture().before,record=(depth)=>"#509=IFCEXTRUDEDAREASOLID(#504,#2,#203,"+depth+");";const before=base.replace(record("120."),record("+120.")),after=base.replace(record("120."),record("0.5"));');
once("wk-inch-column-source.ifc","wk-column-decimal-source.ifc");
once("inch-column-wk-","column-decimal-wk-");
once("Extrusionstiefe: 120. in","Extrusionstiefe: +120. in");
once('select(input,"144,","input");','select(input,",5","input");');
once("nativeDepth:144","nativeDepth:0.5");
plugin({name:"column-decimal-webkit",setup(builder){
  builder.onLoad({filter:/ifc4-inch-column-webkit-run[.]ts$/u},()=>({contents:source,loader:"ts",resolveDir:dirname(runner)}));
}});
await import(pathToFileURL(runner).href);
