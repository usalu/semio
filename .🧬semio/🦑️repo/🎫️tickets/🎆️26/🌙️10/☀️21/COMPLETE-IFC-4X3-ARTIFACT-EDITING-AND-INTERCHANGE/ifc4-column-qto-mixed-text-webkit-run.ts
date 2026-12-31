/** 🍎 Verifies mixed native column fields, quantities, history and download in system WebKit. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
import {columnQtoFixture} from "./ifc4-column-qto-fixture.ts";
import {safeMillimetrePsets} from "./ifc-column-qto-regression-fixture.ts";
import {expectedMmQto} from "./ifc-r336-qto-regression-values.ts";

const directory=import.meta.dirname,runner=resolve(directory,"ifc-system-webkit-runner.mjs");
let source=readFileSync(runner,"utf8");
const once=(from:string,to:string)=>{
  assert.equal(source.split(from).length,2,from);
  source=source.replace(from,()=>to);
};
const millimetres=process.env.IFC_WK_MIXED_NATIVE_MM==="1";
const before=millimetres?safeMillimetrePsets():columnQtoFixture("metres").before;
const after=millimetres?expectedMmQto(before,"0.5"):columnQtoFixture("metres").after;
const marker="'C1',$,$,#508";
assert.equal(before.split(marker).length,2);
assert.equal(after.split(marker).length,2);
const named=(text:string)=>text.replace(marker,"'Named',$,$,#508");
const described=after.replace(marker,"'Named','Described',$,#508");
const history=[named(before),named(after),described,named(after),named(before),before,named(before),named(after),described,described];
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const sourceFile=resolve(directory,millimetres?"🗑️generated/wk-mixed-column-mm-qto-source.ifc":"🗑️generated/wk-mixed-column-qto-source.ifc");
await Bun.write(sourceFile,before);
const baseProbe="./ifc4-column-qto-mixed-text-webkit-probe.js";
const probe=millimetres?"./🗑️generated/wk-mixed-column-mm-qto-probe.js":baseProbe;
if(millimetres){
  const base=readFileSync(resolve(directory,baseProbe),"utf8");
  const old='select(await enabled("ifc-column-depth"),"4.","input");';
  assert.equal(base.split(old).length,2);
  await Bun.write(resolve(directory,probe),base.replace(old,'select(await enabled("ifc-column-depth"),".5","input");').replace("Extrusion depth: 3. m","Extrusion depth: 3000. mm"));
}
once("./ifc-system-webkit-quantity-probe.js",probe);
const original=source.indexOf('const fixture = await readFile(resolve(',source.indexOf('if (mode === "quantity")'));
const endOfFixture=source.indexOf('  files.set("proof-quantity.ifc"',original);
assert.ok(original>0&&endOfFixture>original);
source=source.slice(0,original)+`const fixture=await readFile(${JSON.stringify(sourceFile)});
  assert.equal(sha(fixture),${JSON.stringify(sha(before))});
`+source.slice(endOfFixture);
const vector=source.indexOf('const vector = '),endOfVector=source.indexOf('\n',vector);
assert.ok(vector>0&&endOfVector>vector);
source=source.slice(0,vector)+`const vector=${JSON.stringify(history.map(sha))};`+source.slice(endOfVector);
const start=source.indexOf("  child = spawn("),end=source.indexOf("    application.href",start);
assert.ok(start>0&&end>start);
source=source.slice(0,start)+"  child = spawn(resolve(host), [\n"+source.slice(end);
once('  let admissionTail = ','  timeout = setTimeout(cancel, 60000);\n  let admissionTail = ');
const result=source.indexOf('    const area = Buffer.from('),last=source.indexOf('  } else if (mode === "real" || mode === "positive")',result);
assert.ok(result>0&&last>result);
source=source.slice(0,result)+`    const edited=Buffer.from(${JSON.stringify(described)});
    assert.deepEqual(receipt.history,vector);
    assert.deepEqual(Buffer.from(receipt.ifc),edited);
    assert.equal(receipt.rasterChanged,true);
    assert.equal(receipt.nativeDownload,true);
    assert.deepEqual(await readFile(nativeOutput),edited);
    assert.equal(sha(await readFile(join(root,".ifc-poc.json"))),expected);
    const proof=JSON.stringify({manifest:expected,engine:receipt.engine,selected:512,exactEvents:receipt.history.length,rasterChanged:true,fileSha256:sha(edited),nativeDownload:true});
    await writeFile(resolve(output),proof+"\\n",{flag:"wx"});
    console.log(proof);
`+source.slice(last);
plugin({name:"mixed-column-qto-webkit",setup(builder){
  builder.onLoad({filter:/ifc-system-webkit-runner[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(runner)}));
}});
process.argv.push("quantity");
await import(pathToFileURL(runner).href);
